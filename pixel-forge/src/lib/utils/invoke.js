// Safe invoke wrapper with error boundary
import { invoke } from '@tauri-apps/api/core';

/**
 * Wrap a Tauri invoke call with error handling.
 * Returns [result, error] tuple — null error means success.
 */
export async function safeInvoke(command, args = {}) {
  try {
    const result = await invoke(command, args);
    return [result, null];
  } catch (e) {
    console.error(`[PixelForge] invoke('${command}') failed:`, e);
    return [null, String(e)];
  }
}

/**
 * Wrap an async operation with error handling.
 * Returns [result, error] tuple.
 */
export async function safeAsync(fn) {
  try {
    const result = await fn();
    return [result, null];
  } catch (e) {
    console.error('[PixelForge] async error:', e);
    return [null, String(e)];
  }
}
