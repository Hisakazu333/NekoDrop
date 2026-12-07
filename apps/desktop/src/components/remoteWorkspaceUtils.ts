import type { TrustedDeviceDto } from "../types";

export function parentPath(path: string) {
  const parts = path.replace(/\\/g, "/").split("/").filter(Boolean);
  parts.pop();
  return parts.length ? parts.join("/") : ".";
}

export function formatSize(bytes: number) {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export function displayName(deviceId: string, name: string, trustedDevices: TrustedDeviceDto[]) {
  return trustedDevices.find((device) => device.device_id === deviceId)?.alias || name;
}

export function entryContainsFile(
  entry: { path: string; is_directory: boolean } | null,
  filePath: string | null
) {
  if (!entry || !filePath) return false;
  return filePath === entry.path ||
    (entry.is_directory && filePath.startsWith(`${entry.path.replace(/\/$/, "")}/`));
}
