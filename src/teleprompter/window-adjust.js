/*
 * TeleOFlow - based on Flow by Waled Alturkmani (LumoRez07).
 * Copyright (C) 2026 Alexander Predl (Harveyhase68)
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 */

// Free moving / resizing of the overlay plus the look of the click-through "ghost" mode.

import {
  MIN_WIDTH,
  MIN_HEIGHT,
  REMOTE_RAIL_WINDOW_GUTTER,
  normalizeScaleFactor,
  logicalValueToPhysical
} from "./layout.js";

const RESIZE_DIRECTIONS = [
  ["n", "North"],
  ["s", "South"],
  ["w", "West"],
  ["e", "East"],
  ["nw", "NorthWest"],
  ["ne", "NorthEast"],
  ["sw", "SouthWest"],
  ["se", "SouthEast"]
];

// An OS drag swallows all webview events, so "the user is adjusting" is a time window
// that every further move/resize event keeps open.
const ADJUST_IDLE_MS = 900;
const PERSIST_DEBOUNCE_MS = 250;

export function createWindowAdjuster({
  state,
  saveState,
  getSpeedRailWindowGutter = () => 0,
  getSidePanelWindowGutter = () => 0,
  getBottomDockWindowGutter = () => 0,
  setSpeedRailGutter = () => {},
  getIsCollapsed = () => false,
  onResized = () => {},
  tauriWindow = window.__TAURI__?.window,
  tauriEvent = window.__TAURI__?.event
} = {}) {
  let adjustingUntil = 0;
  let persistTimer = 0;
  let resizeFrame = 0;

  function isLayoutBusy() {
    return getIsCollapsed() || [
      "teleprompter-collapsing",
      "teleprompter-expanding",
      "teleprompter-collapsed",
      "transition-to-script-manager",
      "transition-to-prompter",
      "transition-to-notch",
      "script-manager-open"
    ].some((name) => document.body.classList.contains(name));
  }

  async function readGeometry() {
    const appWindow = tauriWindow.getCurrentWindow();
    const [position, size, rawScale] = await Promise.all([
      appWindow.outerPosition(),
      appWindow.innerSize(),
      appWindow.scaleFactor()
    ]);
    const scale = normalizeScaleFactor(rawScale);
    const speedGutter = getSpeedRailWindowGutter();
    const sideGutter = getSidePanelWindowGutter();
    const sideSpace = speedGutter + REMOTE_RAIL_WINDOW_GUTTER + sideGutter + (sideGutter > 0 ? 14 : 0);

    return {
      x: position.x + logicalValueToPhysical(speedGutter, scale),
      y: position.y,
      width: Math.max(Math.round(size.width / scale - sideSpace), MIN_WIDTH),
      height: Math.max(Math.round(size.height / scale - getBottomDockWindowGutter()), MIN_HEIGHT)
    };
  }

  async function applyGeometry({ persist }) {
    if (isLayoutBusy()) return;

    const geometry = await readGeometry();
    Object.assign(state.window, geometry, { preset: "custom" });
    setSpeedRailGutter(getSpeedRailWindowGutter());
    onResized();

    if (persist) {
      Object.assign(state, saveState({ window: { ...state.window } }));
    }
  }

  function handleWindowChanged() {
    if (performance.now() > adjustingUntil) return;
    adjustingUntil = performance.now() + ADJUST_IDLE_MS;

    if (!resizeFrame) {
      resizeFrame = requestAnimationFrame(() => {
        resizeFrame = 0;
        applyGeometry({ persist: false }).catch(console.error);
      });
    }

    clearTimeout(persistTimer);
    persistTimer = window.setTimeout(() => {
      applyGeometry({ persist: true }).catch(console.error);
    }, PERSIST_DEBOUNCE_MS);
  }

  function startAdjust(event, action) {
    if (event.button !== 0) return;
    event.preventDefault();
    event.stopPropagation();
    adjustingUntil = performance.now() + ADJUST_IDLE_MS * 4;
    action(tauriWindow.getCurrentWindow()).catch(console.error);
  }

  function createHandles() {
    const host = document.querySelector(".teleprompter-app");
    if (!host) return;

    for (const [name, direction] of RESIZE_DIRECTIONS) {
      const grip = document.createElement("div");
      grip.className = `resize-grip resize-grip-${name}`;
      grip.addEventListener("pointerdown", (event) => {
        startAdjust(event, (appWindow) => appWindow.startResizeDragging(direction));
      });
      host.appendChild(grip);
    }

    const move = document.createElement("div");
    move.className = "move-grip";
    move.title = "Ctrl+Shift+F10: Ghost / Ctrl+Shift+F9: Edit";
    move.innerHTML = '<i class="ph ph-arrows-out-cardinal" aria-hidden="true"></i>';
    move.addEventListener("pointerdown", (event) => {
      startAdjust(event, (appWindow) => appWindow.startDragging());
    });
    host.appendChild(move);

    // Empty areas of the footer move the window too.
    document.querySelector("#teleprompterFooter")?.addEventListener("pointerdown", (event) => {
      if (event.target.closest("button, input")) return;
      startAdjust(event, (appWindow) => appWindow.startDragging());
    });
  }

  function applyGhostOpacity() {
    const percent = Math.min(Math.max(Number(state.desktop?.ghostOpacity ?? 35), 0), 90);
    document.documentElement.style.setProperty("--ghost-opacity", `${percent}%`);
  }

  async function bind() {
    if (!tauriWindow?.getCurrentWindow) return;

    createHandles();
    applyGhostOpacity();
    window.addEventListener("storage", applyGhostOpacity);

    const appWindow = tauriWindow.getCurrentWindow();
    await appWindow.onMoved(handleWindowChanged);
    await appWindow.onResized(handleWindowChanged);
    await tauriEvent?.listen("flow-clickthrough-changed", (event) => {
      applyGhostOpacity();
      document.body.classList.toggle("ghost-mode", Boolean(event.payload));
    });
  }

  return { bind };
}
