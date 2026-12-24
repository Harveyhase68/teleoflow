/*
 * TeleOFlow - based on Flow by Waled Alturkmani (LumoRez07).
 * Copyright (C) 2026 Alexander Predl (Harveyhase68)
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 */

// Aligns a Whisper transcript with the script. `accuracy` (0.5 - 0.95) controls both
// how similar two words must be and how much of the script may be skipped.

// Words that may be left out when reading (only at lower accuracy) and that are
// ignored when they are spoken but not in the script.
const FILLERS = {
  en: ["um", "uh", "uhm", "erm", "hmm", "ah", "eh", "like", "so", "well", "now", "okay", "ok", "just", "actually",
    "basically", "really", "right", "then", "also", "and", "the", "a", "an"],
  de: ["äh", "ähm", "hm", "hmm", "mh", "also", "so", "ja", "nun", "jetzt", "halt", "eben", "mal", "dann", "doch",
    "eigentlich", "quasi", "sozusagen", "genau", "okay", "ok", "und", "der", "die", "das", "ein", "eine"]
};

const CONTRACTIONS = {
  en: {
    "won't": "will not", "can't": "can not", "cannot": "can not", "shan't": "shall not", "let's": "let us",
    "it's": "it is", "that's": "that is", "there's": "there is", "what's": "what is", "here's": "here is",
    "he's": "he is", "she's": "she is", "who's": "who is", "gonna": "going to", "wanna": "want to"
  },
  de: {
    "gibt's": "gibt es", "geht's": "geht es", "ist's": "ist es", "hab's": "habe es", "wie's": "wie es",
    "so'n": "so ein", "hab": "habe", "ne": "eine", "nen": "einen", "gibts": "gibt es", "gehts": "geht es"
  }
};

const EN_SUFFIXES = [["n't", " not"], ["'ll", " will"], ["'re", " are"], ["'ve", " have"], ["'m", " am"], ["'d", " would"]];

const NUMBERS = {
  en: ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"],
  de: ["null", "eins", "zwei", "drei", "vier", "fünf", "sechs", "sieben", "acht", "neun", "zehn", "elf", "zwölf"]
};

export function normalizeSpokenWord(text, language = "en") {
  const lang = language.startsWith("de") ? "de" : language.startsWith("en") ? "en" : "";
  const cleaned = String(text || "")
    .normalize("NFC")
    .toLowerCase()
    .replace(/[’‘`´]/g, "'")
    .replace(/ß/g, "ss")
    .replace(/[^\p{L}\p{M}\p{N}']+/gu, " ")
    .trim();

  return cleaned.split(/\s+/).flatMap((raw) => {
    let word = raw.replace(/^'+|'+$/g, "");
    if (!word) return [];

    if (CONTRACTIONS[lang]?.[word]) {
      word = CONTRACTIONS[lang][word];
    } else if (lang === "en") {
      const suffix = EN_SUFFIXES.find(([end]) => word.endsWith(end) && word.length > end.length);
      if (suffix) word = word.slice(0, -suffix[0].length) + suffix[1];
    }

    return word.split(" ").map((part) => {
      const number = /^\d+$/.test(part) ? NUMBERS[lang]?.[Number(part)] : null;
      return number || part.replace(/'/g, "");
    }).filter(Boolean);
  });
}

export function buildScriptTokens(words, language) {
  return words.flatMap((word, wordIndex) => normalizeSpokenWord(word, language).map((text) => ({ text, wordIndex })));
}

export function wordSimilarity(a, b) {
  if (a === b) return 1;
  if (!a || !b) return 0;

  let previous = Array.from({ length: b.length + 1 }, (_, index) => index);
  for (let i = 1; i <= a.length; i += 1) {
    const current = [i];
    for (let j = 1; j <= b.length; j += 1) {
      current[j] = Math.min(previous[j] + 1, current[j - 1] + 1, previous[j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1));
    }
    previous = current;
  }

  return 1 - previous[b.length] / Math.max(a.length, b.length);
}

function rulesFor(accuracy) {
  if (accuracy >= 0.85) return { maxSkip: 0, skipFillers: false, resyncLength: 3, resyncWindow: 30 };
  if (accuracy >= 0.7) return { maxSkip: 1, skipFillers: true, resyncLength: 3, resyncWindow: 40 };
  if (accuracy >= 0.6) return { maxSkip: 2, skipFillers: true, resyncLength: 2, resyncWindow: 25 };
  return { maxSkip: 4, skipFillers: true, resyncLength: 2, resyncWindow: 40 };
}

/**
 * Returns the index of the last script token covered by the utterance, or -1.
 * `start` is the first script token that has not been read yet.
 */
export function matchUtterance(script, start, spoken, { accuracy = 0.7, language = "en", looseStart = false } = {}) {
  const fillers = new Set(FILLERS[language.startsWith("de") ? "de" : "en"]);
  const rules = rulesFor(accuracy);
  const similar = (heard, expected) => {
    if (heard === expected) return true;
    // Very short words differ completely with one letter ("in" / "an").
    if (Math.min(heard.length, expected.length) <= 3 && accuracy >= 0.6) return false;
    return wordSimilarity(heard, expected) >= accuracy - 0.001;
  };

  let position = start;
  let last = -1;

  for (let i = 0; i < spoken.length && position < script.length; i += 1) {
    const heard = spoken[i];
    const accept = (index, used = 1) => {
      last = index;
      position = index + 1;
      i += used - 1;
    };

    if (similar(heard, script[position].text)) {
      accept(position);
      continue;
    }

    // Compound written as two words (or the other way round): "Tele prompter".
    if (i + 1 < spoken.length && similar(heard + spoken[i + 1], script[position].text)) {
      accept(position, 2);
      continue;
    }
    if (position + 1 < script.length && similar(heard, script[position].text + script[position + 1].text)) {
      accept(position + 1);
      continue;
    }

    // A spoken filler that is not the expected word never moves the text.
    if (fillers.has(heard)) continue;

    // Small skip ahead.
    const skipLimit = looseStart && last < 0 ? Math.max(rules.maxSkip, 1) : rules.maxSkip;
    let skipped = 0;
    let found = -1;
    for (let j = position + 1; j < script.length && j <= position + 12; j += 1) {
      if (!(rules.skipFillers && fillers.has(script[j - 1].text))) skipped += 1;
      if (skipped > skipLimit) break;
      if (similar(heard, script[j].text)) {
        found = j;
        break;
      }
    }
    const confirmed = i + 1 < spoken.length && found + 1 < script.length && similar(spoken[i + 1], script[found + 1].text);
    // A single short word is too weak to justify jumping over real words.
    if (found >= 0 && (skipped === 0 || heard.length >= 4 || confirmed)) {
      accept(found);
      continue;
    }

    // Resync: several words in a row match further ahead (a sentence was left out).
    const length = rules.resyncLength;
    if (i + length <= spoken.length) {
      const end = Math.min(script.length - length, position + rules.resyncWindow);
      for (let j = position; j <= end; j += 1) {
        if (spoken.slice(i, i + length).every((word, offset) => similar(word, script[j + offset].text))) {
          accept(j + length - 1, length);
          break;
        }
      }
    }
  }

  return last;
}
