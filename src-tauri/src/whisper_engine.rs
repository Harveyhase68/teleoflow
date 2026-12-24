/*
 * TeleOFlow - based on Flow by Waled Alturkmani (LumoRez07).
 * Copyright (C) 2026 Alexander Predl (Harveyhase68)
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 */

//! Speech recognition through a local whisper.cpp installation: `whisper-server.exe`
//! keeps the model loaded, we send it the current utterance a little more than once
//! per second.

use std::{
    collections::VecDeque,
    net::{SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        mpsc::{channel, Receiver, Sender},
        Mutex,
    },
    thread,
    time::{Duration, Instant},
};

use tauri::{AppHandle, Manager};

use crate::voice_engine::{emit_tracking_error, emit_tracking_text};

const SERVER_EXE: &str = "whisper-server.exe";
const SAMPLE_RATE: usize = 16_000;
const FRAME_SAMPLES: usize = SAMPLE_RATE * 30 / 1000;
const PREROLL_FRAMES: usize = 10;
const SILENCE_END_FRAMES: usize = 20; // 600 ms of silence closes an utterance
const PARTIAL_EVERY_SAMPLES: usize = SAMPLE_RATE * 7 / 10;
const MIN_PARTIAL_SAMPLES: usize = SAMPLE_RATE / 2;
const MAX_UTTERANCE_SAMPLES: usize = SAMPLE_RATE * 10;
const MIN_REQUEST_SAMPLES: usize = SAMPLE_RATE * 11 / 10; // whisper rejects < 1 s
const MIN_SPEECH_RMS: f32 = 0.012;

#[derive(Default)]
pub(crate) struct WhisperState {
    server: Mutex<Option<WhisperServer>>,
}

struct WhisperServer {
    child: Child,
    dir: PathBuf,
    port: u16,
}

impl Drop for WhisperServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl WhisperState {
    pub(crate) fn shutdown(&self) {
        self.server
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take();
    }

    pub(crate) fn port(&self) -> Option<u16> {
        self.server
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .as_ref()
            .map(|server| server.port)
    }

    fn ensure_server(&self, configured_dir: &str) -> Result<(), String> {
        let dir = resolve_whisper_dir(configured_dir)?;
        let mut server = self
            .server
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        if let Some(running) = server.as_mut() {
            if running.dir == dir && matches!(running.child.try_wait(), Ok(None)) {
                return Ok(());
            }
        }

        server.take();
        *server = Some(start_server(dir)?);
        Ok(())
    }
}

/// Starts the server (if needed) off the UI thread; loading the model takes seconds.
#[tauri::command]
pub(crate) async fn prepare_whisper(app: AppHandle, whisper_dir: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<WhisperState>().ensure_server(&whisper_dir)
    })
    .await
    .map_err(|error| error.to_string())?
}

fn resolve_whisper_dir(configured: &str) -> Result<PathBuf, String> {
    let configured = configured.trim().trim_matches('"');
    if !configured.is_empty() {
        let dir = PathBuf::from(configured);
        return if dir.join(SERVER_EXE).is_file() {
            Ok(dir)
        } else {
            Err(format!("{SERVER_EXE} not found in {configured}"))
        };
    }

    std::env::var_os("PATH")
        .and_then(|path| std::env::split_paths(&path).find(|dir| dir.join(SERVER_EXE).is_file()))
        .ok_or_else(|| {
            format!("{SERVER_EXE} not found. Set the Whisper folder in Settings > voice tracking.")
        })
}

fn find_model(dir: &Path) -> Result<PathBuf, String> {
    let mut models = [dir.join("models"), dir.to_path_buf()]
        .iter()
        .filter_map(|folder| std::fs::read_dir(folder).ok())
        .flatten()
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().to_ascii_lowercase())
                .unwrap_or_default();
            // ".en" models cannot transcribe German.
            name.starts_with("ggml-") && name.ends_with(".bin") && !name.contains(".en")
                && !name.contains("silero")
        })
        .collect::<Vec<_>>();

    let rank = |path: &PathBuf| {
        let name = path.to_string_lossy().to_ascii_lowercase();
        ["large-v3-turbo", "small", "medium", "base", "large", "tiny"]
            .iter()
            .position(|candidate| name.contains(candidate))
            .unwrap_or(usize::MAX)
    };
    models.sort_by_key(rank);
    models
        .into_iter()
        .next()
        .ok_or_else(|| format!("No multilingual ggml-*.bin model found in {}", dir.display()))
}

fn start_server(dir: PathBuf) -> Result<WhisperServer, String> {
    let model = find_model(&dir)?;
    let port = TcpListener::bind("127.0.0.1:0")
        .and_then(|listener| listener.local_addr())
        .map_err(|error| format!("No free local port for Whisper: {error}"))?
        .port();

    let mut command = Command::new(dir.join(SERVER_EXE));
    command
        .current_dir(&dir)
        .arg("-m")
        .arg(&model)
        .args(["--host", "127.0.0.1", "--port", &port.to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let child = command
        .spawn()
        .map_err(|error| format!("Failed to start {SERVER_EXE}: {error}"))?;
    kill_with_parent(&child);

    let mut server = WhisperServer { child, dir, port };
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    let started = Instant::now();

    while started.elapsed() < Duration::from_secs(90) {
        if let Ok(Some(status)) = server.child.try_wait() {
            return Err(format!("{SERVER_EXE} exited during startup ({status})"));
        }
        if TcpStream::connect_timeout(&address, Duration::from_millis(200)).is_ok() {
            return Ok(server);
        }
        thread::sleep(Duration::from_millis(150));
    }

    Err("Whisper did not become ready in time".into())
}

/// A job object makes Windows end the server even if Flow crashes, so it never
/// keeps the GPU memory occupied.
#[cfg(windows)]
fn kill_with_parent(child: &Child) {
    use std::{os::windows::io::AsRawHandle, sync::OnceLock};
    use windows::Win32::{
        Foundation::HANDLE,
        System::JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
            SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        },
    };

    static JOB: OnceLock<Option<isize>> = OnceLock::new();

    let job = JOB.get_or_init(|| unsafe {
        let job = CreateJobObjectW(None, None).ok()?;
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &limits as *const _ as *const _,
            std::mem::size_of_val(&limits) as u32,
        )
        .ok()?;
        Some(job.0 as isize)
    });

    if let Some(job) = job {
        unsafe {
            let _ = AssignProcessToJobObject(
                HANDLE(*job as *mut _),
                HANDLE(child.as_raw_handle() as *mut _),
            );
        }
    }
}

#[cfg(not(windows))]
fn kill_with_parent(_child: &Child) {}

/// The returned sender takes 16 kHz mono samples; dropping it ends the worker.
pub(crate) fn spawn_worker(app: AppHandle, port: u16, language: String) -> Sender<Vec<i16>> {
    let (sender, receiver) = channel();
    thread::spawn(move || run_worker(app, port, language, receiver));
    sender
}

#[derive(Default)]
struct Segmenter {
    pending: Vec<i16>,
    preroll: VecDeque<Vec<i16>>,
    utterance: Vec<i16>,
    speaking: bool,
    silent_frames: usize,
    samples_since_request: usize,
    noise_floor: f32,
}

impl Segmenter {
    /// Consumes one frame; returns true when the current utterance is complete.
    fn push(&mut self, frame: Vec<i16>) -> bool {
        let energy = frame
            .iter()
            .map(|sample| {
                let value = *sample as f32 / i16::MAX as f32;
                value * value
            })
            .sum::<f32>()
            / frame.len().max(1) as f32;
        let rms = energy.sqrt();
        let voiced = rms > (self.noise_floor * 3.0).max(MIN_SPEECH_RMS);

        if !voiced && !self.speaking {
            self.noise_floor = self.noise_floor * 0.95 + rms * 0.05;
            self.preroll.push_back(frame);
            if self.preroll.len() > PREROLL_FRAMES {
                self.preroll.pop_front();
            }
            return false;
        }

        if !self.speaking {
            self.speaking = true;
            self.utterance.extend(self.preroll.drain(..).flatten());
        }

        self.silent_frames = if voiced { 0 } else { self.silent_frames + 1 };
        self.samples_since_request += frame.len();
        self.utterance.extend(frame);

        self.silent_frames >= SILENCE_END_FRAMES || self.utterance.len() >= MAX_UTTERANCE_SAMPLES
    }

    fn partial_due(&self) -> bool {
        self.speaking
            && self.utterance.len() >= MIN_PARTIAL_SAMPLES
            && self.samples_since_request >= PARTIAL_EVERY_SAMPLES
    }

    fn reset(&mut self) {
        self.utterance.clear();
        self.speaking = false;
        self.silent_frames = 0;
        self.samples_since_request = 0;
    }
}

fn run_worker(app: AppHandle, port: u16, language: String, receiver: Receiver<Vec<i16>>) {
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => return emit_tracking_error(&app, format!("Whisper worker failed: {error}")),
    };
    let client = match reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(30))
        .build()
    {
        Ok(client) => client,
        Err(error) => return emit_tracking_error(&app, format!("Whisper worker failed: {error}")),
    };

    let url = format!("http://127.0.0.1:{port}/inference");
    let short_language = language.split('-').next().unwrap_or("en").to_string();
    let mut segmenter = Segmenter::default();

    let transcribe = |samples: &[i16], stage: &str| {
        match runtime.block_on(request_transcript(&client, &url, &short_language, samples)) {
            Ok(text) if !text.is_empty() => emit_tracking_text(&app, stage, &language, text),
            Ok(_) => {}
            Err(error) => emit_tracking_error(&app, format!("Whisper request failed: {error}")),
        }
    };

    while let Ok(chunk) = receiver.recv() {
        segmenter.pending.extend(chunk);
        // Catch up with everything recorded while the last request was running.
        while let Ok(chunk) = receiver.try_recv() {
            segmenter.pending.extend(chunk);
        }

        while segmenter.pending.len() >= FRAME_SAMPLES {
            let frame = segmenter.pending.drain(..FRAME_SAMPLES).collect();
            if segmenter.push(frame) {
                transcribe(&segmenter.utterance, "final");
                segmenter.reset();
            }
        }

        if segmenter.partial_due() {
            segmenter.samples_since_request = 0;
            transcribe(&segmenter.utterance, "partial");
        }
    }
}

fn encode_wav(samples: &[i16]) -> Vec<u8> {
    let count = samples.len().max(MIN_REQUEST_SAMPLES);
    let data_length = (count * 2) as u32;
    let mut wav = Vec::with_capacity(44 + data_length as usize);

    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_length).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // mono
    wav.extend_from_slice(&(SAMPLE_RATE as u32).to_le_bytes());
    wav.extend_from_slice(&(SAMPLE_RATE as u32 * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_length.to_le_bytes());
    for sample in samples {
        wav.extend_from_slice(&sample.to_le_bytes());
    }
    wav.resize(44 + data_length as usize, 0);
    wav
}

async fn request_transcript(
    client: &reqwest::Client,
    url: &str,
    language: &str,
    samples: &[i16],
) -> Result<String, String> {
    const BOUNDARY: &str = "----flow-whisper-boundary";
    let mut body = Vec::new();

    for (name, value) in [
        ("language", language),
        ("temperature", "0"),
        ("response_format", "json"),
        ("no_timestamps", "true"),
    ] {
        body.extend_from_slice(
            format!("--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n")
                .as_bytes(),
        );
    }
    body.extend_from_slice(
        format!("--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"a.wav\"\r\nContent-Type: audio/wav\r\n\r\n")
            .as_bytes(),
    );
    body.extend(encode_wav(samples));
    body.extend_from_slice(format!("\r\n--{BOUNDARY}--\r\n").as_bytes());

    let response = client
        .post(url)
        .header(
            "Content-Type",
            format!("multipart/form-data; boundary={BOUNDARY}"),
        )
        .body(body)
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .map_err(|error| error.to_string())?
        .bytes()
        .await
        .map_err(|error| error.to_string())?;

    let value: serde_json::Value =
        serde_json::from_slice(&response).map_err(|error| error.to_string())?;
    Ok(strip_annotations(
        value.get("text").and_then(|text| text.as_str()).unwrap_or(""),
    ))
}

/// Removes noise markers such as "[Music]" or "(coughs)".
fn strip_annotations(text: &str) -> String {
    let mut depth = 0usize;
    let kept: String = text
        .chars()
        .filter(|character| match character {
            '[' | '(' => {
                depth += 1;
                false
            }
            ']' | ')' => {
                depth = depth.saturating_sub(1);
                false
            }
            _ => depth == 0,
        })
        .collect();
    kept.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Needs a local whisper.cpp install and a speech WAV (16 kHz mono, 16 bit):
    /// FLOW_TEST_WAV=... cargo test --release whisper -- --ignored --nocapture
    #[test]
    #[ignore]
    fn transcribes_a_wav_through_the_local_server() {
        let wav = std::fs::read(std::env::var("FLOW_TEST_WAV").unwrap()).unwrap();
        let language = std::env::var("FLOW_TEST_LANG").unwrap_or_else(|_| "en".into());
        let data = wav.windows(4).position(|part| part == b"data").unwrap() + 8;
        let samples: Vec<i16> = wav[data..]
            .chunks_exact(2)
            .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
            .collect();

        let server = start_server(resolve_whisper_dir("").unwrap()).unwrap();
        let url = format!("http://127.0.0.1:{}/inference", server.port);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let client = reqwest::Client::builder().no_proxy().build().unwrap();

        for _ in 0..2 {
            let started = Instant::now();
            let text = runtime
                .block_on(request_transcript(&client, &url, &language, &samples))
                .unwrap();
            println!("{:?} in {} ms", text, started.elapsed().as_millis());
            assert!(!text.is_empty());
        }
    }
}
