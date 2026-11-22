import "server-only";
import type { Platform } from "@/lib/games";

export function downloadFor(platform: Platform): URL | null {
  const urls = {
    windows: process.env.FLAGG_WINDOWS_DOWNLOAD_URL,
    android: process.env.FLAGG_ANDROID_DOWNLOAD_URL,
    ios: process.env.FLAGG_IOS_DOWNLOAD_URL,
  };
  const value = urls[platform];
  if (!value) return null;
  try {
    const url = new URL(value);
    return url.protocol === "https:" && !url.username && !url.password ? url : null;
  } catch {
    return null;
  }
}
