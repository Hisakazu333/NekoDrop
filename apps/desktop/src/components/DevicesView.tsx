import React, { useState } from "react";
import {
  RiMacbookLine,
  RiShieldCheckLine,
  RiKey2Line,
  RiSendPlane2Line,
  RiEditLine,
  RiDeleteBinLine,
  RiFingerprintLine
} from "@remixicon/react";
import { Avatar } from "@/components/base/avatar/avatar";
import { Button } from "@/components/base/buttons/button";
import { Chip } from "@/components/base/badges/chip";
import { Counter } from "@/components/base/badges/counter";
import { Input } from "@/components/base/input/input";
import { ScrollFade, useScrollFade } from "@/components/foundations/scroll-fade/scroll-fade";
import { useAppContext } from "../context/AppContext";
import type { DeviceDto, TrustedDeviceDto } from "../types";

const AVATAR_COLORS = ["blue", "lime", "pink", "neutral"] as const;

function avatarColorFor(name: string) {
  let hash = 0;
  for (let i = 0; i < name.length; i++) hash = (hash * 31 + name.charCodeAt(i)) >>> 0;
  return AVATAR_COLORS[hash % AVATAR_COLORS.length];
}

function formatTime(ms: number | null | undefined) {
  if (!ms) return "";
  const date = new Date(Number(ms));
  return `${date.getMonth() + 1}/${date.getDate()} ${String(date.getHours()).padStart(2, "0")}:${String(date.getMinutes()).padStart(2, "0")}`;
}

/**
 * 设备管理页（BoardUI 语义化卡片 + Avatar + Button + Input）。
 */
export function DevicesView() {
  const {
    nearbyDevices,
    trustedDevices,
    snapshot,
    requestPairing,
    forgetTrustedDevice,
    setTrustedDeviceAlias,
    setSelectedDeviceId,
    setConnectionCodeOpen,
    setMode,
    sendFilesToDevice,
    busy
  } = useAppContext();
  const [renamingId, setRenamingId] = useState<string | null>(null);
  const [aliasDraft, setAliasDraft] = useState("");
  const scrollFade = useScrollFade();

  const trustedIds = new Set(trustedDevices.map((device) => device.device_id));

  const aim = (deviceId: string) => {
    setSelectedDeviceId(deviceId);
    setConnectionCodeOpen(false);
    setMode("send");
  };

  const nearbyRow = (device: DeviceDto) => {
    const trusted = trustedIds.has(device.id);
    const displayName =
      (trusted && trustedDevices.find((d) => d.device_id === device.id)?.alias) || device.name;
    return (
      <div
        key={device.id}
        className="flex flex-wrap items-center gap-3 px-4 py-3 transition-colors hover:bg-background-secondary-hover"
      >
        <div className="relative shrink-0">
          <Avatar
            size="md"
            color={avatarColorFor(displayName)}
            initials={displayName.slice(0, 1).toUpperCase()}
          />
          <span
            aria-hidden="true"
            className="absolute -bottom-0.5 -end-0.5 size-2.5 rounded-full bg-status-lime-text ring-2 ring-background-secondary-default"
          />
        </div>
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-2">
            <span className="truncate text-body-medium text-text-primary">{displayName}</span>
            <Chip variant="caption" color={trusted ? "lime" : "neutral"}>
              {trusted ? "已配对" : "未配对"}
            </Chip>
          </div>
          <div className="truncate text-caption-1-medium text-text-tertiary">
            <span dir="ltr" className="font-mono">
              {device.host}
            </span>{" "}
            · {device.platform}
            {device.public_key_fingerprint ? (
              <>
                {" "}
                ·{" "}
                <span dir="ltr" className="font-mono">
                  {device.public_key_fingerprint.slice(0, 16)}…
                </span>
              </>
            ) : null}
          </div>
        </div>
        <div className="flex items-center gap-2">
          <Button variant="secondary" size="xs" onClick={() => aim(device.id)}>
            选择
          </Button>
          {trusted ? (
            <Button
              variant="primary"
              size="xs"
              leadingIcon={RiSendPlane2Line}
              disabled={busy === "send"}
              onClick={() => void sendFilesToDevice(device)}
            >
              发送
            </Button>
          ) : (
            <Button
              variant="primary"
              size="xs"
              leadingIcon={RiKey2Line}
              disabled={busy === "pair"}
              onClick={() => void requestPairing(device)}
            >
              配对
            </Button>
          )}
        </div>
      </div>
    );
  };

  const trustedRow = (device: TrustedDeviceDto) => {
    const renaming = renamingId === device.device_id;
    const displayName = device.alias ?? device.device_name;
    const online = nearbyDevices.some((nearby) => nearby.id === device.device_id);

    return (
      <div
        key={device.device_id}
        className="flex flex-wrap items-center gap-3 px-4 py-3 transition-colors hover:bg-background-secondary-hover"
      >
        <div className="relative shrink-0">
          <Avatar
            size="md"
            color={online ? avatarColorFor(displayName) : "neutral"}
            initials={displayName.slice(0, 1).toUpperCase()}
          />
          <span
            aria-hidden="true"
            className={`absolute -bottom-0.5 -end-0.5 size-2.5 rounded-full ring-2 ring-background-secondary-default ${
              online ? "bg-status-lime-text" : "bg-foreground-icon-quaternary"
            }`}
          />
        </div>

        <div className="min-w-0 flex-1">
          {renaming ? (
            <div className="flex flex-wrap items-center gap-2">
              <Input
                aria-label="设备备注名称"
                size="small"
                maxLength={32}
                placeholder={device.device_name}
                value={aliasDraft}
                onChange={setAliasDraft}
                className="max-w-[220px]"
              />
              <Button
                variant="primary"
                size="xs"
                onClick={() =>
                  void setTrustedDeviceAlias(device.device_id, aliasDraft).then(() =>
                    setRenamingId(null)
                  )
                }
              >
                保存
              </Button>
              <Button variant="secondary" size="xs" onClick={() => setRenamingId(null)}>
                取消
              </Button>
            </div>
          ) : (
            <>
              <div className="flex items-center gap-2">
                <span className="truncate text-body-medium text-text-primary">{displayName}</span>
                {device.alias && (
                  <span className="truncate text-caption-1-medium text-text-tertiary">
                    （{device.device_name}）
                  </span>
                )}
                <Chip variant="caption" color={online ? "lime" : "neutral"}>
                  {online ? "在线" : "离线"}
                </Chip>
              </div>
              <div className="truncate text-caption-1-medium text-text-tertiary">
                已配对 · 最近见到 {formatTime(device.last_seen_at_ms)} ·{" "}
                <span dir="ltr" className="font-mono">
                  {device.public_key_fingerprint.slice(0, 16)}…
                </span>
              </div>
            </>
          )}
        </div>

        {!renaming && (
          <div className="flex items-center gap-1.5">
            <Button variant="secondary" size="xs" onClick={() => aim(device.device_id)}>
              选择
            </Button>
            <Button
              variant="secondary"
              size="xs"
              leadingIcon={RiEditLine}
              onClick={() => {
                setRenamingId(device.device_id);
                setAliasDraft(device.alias ?? "");
              }}
            >
              备注
            </Button>
            <Button
              variant="danger"
              size="xs"
              leadingIcon={RiDeleteBinLine}
              onClick={() => void forgetTrustedDevice(device)}
            >
              忘记
            </Button>
          </div>
        )}
      </div>
    );
  };

  return (
    <div className="relative flex min-h-0 flex-1 flex-col">
      <div
        onScroll={scrollFade.onScroll}
        className="flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto overscroll-contain px-6 py-5"
      >
        {/* Header */}
        <div className="flex flex-col gap-1">
          <h2 className="text-title-2-medium text-text-primary">设备</h2>
          <p className="text-body-2-regular text-text-secondary">
            同一局域网内的 NekoDrop 会自动出现；配对后可走已认证加密会话并免确认接收
          </p>
        </div>

        {/* Local Identity Card */}
        <section className="flex flex-col gap-2.5 rounded-2xl border border-border-button-default bg-background-secondary-default p-4">
          <div className="flex items-center justify-between gap-2">
            <div className="flex items-center gap-2">
              <RiMacbookLine className="size-4 text-foreground-icon-primary" aria-hidden />
              <span className="text-body-medium text-text-primary">
                本机 · {snapshot?.device_name ?? "这台电脑"}
              </span>
            </div>
            <Chip variant="caption" color="blue">
              {snapshot?.device_identity.platform ?? "Desktop"}
            </Chip>
          </div>
          <div className="flex flex-wrap items-center gap-2 text-caption-1-medium text-text-secondary">
            <RiFingerprintLine className="size-4 shrink-0 text-foreground-icon-tertiary" aria-hidden />
            <span>设备指纹：</span>
            <code
              dir="ltr"
              className="rounded-md bg-background-tertiary-default px-2 py-0.5 font-mono text-caption-1-medium text-text-primary select-text"
            >
              {snapshot?.device_identity.public_key_fingerprint ?? "—"}
            </code>
          </div>
        </section>

        {/* Nearby Devices */}
        <section className="flex flex-col gap-2.5">
          <div className="flex items-center gap-2">
            <span className="text-body-medium text-text-primary">附近设备</span>
            <Counter color={nearbyDevices.length > 0 ? "primary" : "neutral"}>
              {nearbyDevices.length}
            </Counter>
          </div>
          <div className="overflow-hidden rounded-2xl border border-border-button-default bg-background-secondary-default">
            {nearbyDevices.length === 0 ? (
              <div className="p-4 text-body-2-regular text-text-tertiary">
                还没有发现附近设备。确认对方也打开了 NekoDrop，且两台设备在同一网络。
              </div>
            ) : (
              <div className="divide-y divide-separator-border">
                {nearbyDevices.map(nearbyRow)}
              </div>
            )}
          </div>
        </section>

        {/* Trusted Devices */}
        <section className="flex flex-col gap-2.5">
          <div className="flex items-center gap-2">
            <RiShieldCheckLine className="size-4 text-status-lime-text" aria-hidden />
            <span className="text-body-medium text-text-primary">已配对设备</span>
            <Counter>{trustedDevices.length}</Counter>
          </div>
          <div className="overflow-hidden rounded-2xl border border-border-button-default bg-background-secondary-default">
            {trustedDevices.length === 0 ? (
              <div className="p-4 text-body-2-regular text-text-tertiary">
                尚未配对任何设备。配对后可校验对方长期公钥并启用可信接收。
              </div>
            ) : (
              <div className="divide-y divide-separator-border">
                {trustedDevices.map(trustedRow)}
              </div>
            )}
          </div>
        </section>
      </div>
      <ScrollFade progress={scrollFade.progress} />
    </div>
  );
}
