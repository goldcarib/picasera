// src/utils/ipc.ts
import { invoke } from '@tauri-apps/api/core';

let pendingRequests = 0;
const MAX_CONCURRENT_REQUESTS = 5;
const queue: (() => void)[] = [];

/**
 * Limit the number of simultaneous IPC calls to Rust.
 * This prevents the UI from freezing when loading thousands of thumbnails.
 */
export async function throttledInvoke<T>(cmd: string, args: any = {}): Promise<T> {
  // If we are at the limit, wait in line
  if (pendingRequests >= MAX_CONCURRENT_REQUESTS) {
    await new Promise<void>((resolve) => queue.push(resolve));
  }

  pendingRequests++;
  
  try {
    return await invoke<T>(cmd, args);
  } finally {
    pendingRequests--;
    
    // Once finished, tell the next person in line they can go
    const nextInLine = queue.shift();
    if (nextInLine) {
      nextInLine();
    }
  }
}