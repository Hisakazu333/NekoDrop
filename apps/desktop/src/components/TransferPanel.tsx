import React, { useState } from "react";
import {
  RiShieldKeyholeLine,
  RiInboxArchiveLine,
  RiArrowUpLine,
  RiDownload2Line,
  RiTimeLine,
  RiPauseLine,
  RiPlayLine,
  RiCloseLine,
  RiDeleteBinLine,
  RiSettings3Line,
  RiMacbookLine,
  RiCheckLine
} from "@remixicon/react";
import { Button } from "@/components/base/buttons/button";
import { CloseButton } from "@/components/base/buttons/close-button";
import { Chip } from "@/components/base/badges/chip";
import { Counter } from "@/components/base/badges/counter";
import {
  SegmentedControl,
  SegmentedControlItem
} from "@/components/base/segmented-control/segmented-control";
import { Switch } from "@/components/base/switch/switch";
import { Select, SelectItem } from "@/components/base/select/select";
import { Input } from "@/components/base/input/input";
import { ScrollFade, useScrollFade } from "@/components/foundations/scroll-fade/scroll-fade";
import { cx } from "@/utils/cx";
import { useAppContext } from "../context/AppContext";
import { formatBytes } from "../transferProgress";
import type { TransferStatusDto } from "../types";

function formatEta(seconds: number | null) {
  if (seconds == null || !Number.isFinite(seconds)) return "";
  if (seconds < 60) return `${Math.max(1, Math.round(seconds))} 秒`;
  const minutes = Math.floor(seconds / 60);
  if (minutes < 60) return `${minutes} 分`;
  return `${Math.floor(minutes / 60)} 时`;
}

interface TransferPanelProps {
  onClose: () => void;
  section?: "activity" | "control" | "all";
}

/**
 * 右侧控制中心 & 主舞台活动卡（BoardUI 组件 + Muse × Studio 审批与三步协议确认卡片）。
 */
export function TransferPanel({ onClose, section = "all" }: TransferPanelProps) {
  const {
    transferStatus,
    sendTransferStatus,
    receiveTransferStatus,
    transferMetrics,
    pendingReceiveOffer,
    pendingPairingRequest,
    respondReceiveOffer,
    respondPairingRequest,
    cancelCurrentTransfer,
    pauseCurrentTransfer,
    sendQueue,
    resumeQueuedSendById,
    cancelQueuedSend,
    clearSendQueue,
    busy,
    snapshot,
    receivePolicy,
    updateReceivePolicy,
    updateIrohReceiveMode,
    updateOrganizeByDevice,
    autoCopyTextSnippets,
    setTextSnippetAutoCopy,
    sendLimitInput,
    setSendLimitInput,
    saveSendLimit,
    setMode
  } = useAppContext();

  const [tab, setTab] = useState<"queue" | "policy">("queue");
  const scrollFade = useScrollFade();
  const activity = section !== "control";
  const control = section !== "activity";

  // 合并去重当前活跃的发送与接收状态（优先读独立槽位，兼容旧快照）
  const activeStatuses: TransferStatusDto[] = [];
  const pushStatus = (status: TransferStatusDto | null) => {
    if (!status) return;
    if (status.phase === "listening" || status.phase === "idle") return;
    if (
      activeStatuses.some(
        (existing) =>
          existing.direction === status.direction && existing.updated_at_ms === status.updated_at_ms
      )
    ) {
      return;
    }
    activeStatuses.push(status);
  };
  if (sendTransferStatus || receiveTransferStatus) {
    pushStatus(sendTransferStatus);
    pushStatus(receiveTransferStatus);
  } else {
    pushStatus(transferStatus);
  }

  const renderStatusCard = (status: TransferStatusDto, idx: number) => {
    const phase = status.phase;
    const isSend = status.direction === "send";
    const percent = Math.max(0, Math.min(100, Math.round((status.progress ?? 0) * 100)));
    const speed = transferMetrics.speedBytesPerSecond;
    const eta = formatEta(transferMetrics.etaSeconds);
    const isTerminal = [
      "done",
      "succeeded",
      "completed",
      "sent_unconfirmed",
      "failed",
      "cancelled",
      "declined",
      "expired",
      "closed",
      "blocked"
    ].includes(phase);

    const titleMap: Record<string, string> = {
      awaiting_approval: isSend ? "等待对方确认" : "等待本机确认",
      connecting: "连接中",
      negotiating: "协商加密会话",
      transferring: isSend ? "正在发送" : "正在接收",
      verifying: isSend ? "等待对方校验落盘" : "校验完整性",
      done: isSend ? "发送完成" : "接收完成",
      succeeded: isSend ? "发送完成" : "接收完成",
      failed: isSend ? "发送失败" : "接收失败",
      completed: isSend ? "发送完成 · 对方已校验" : "接收完成",
      sent_unconfirmed: "已发送 · 接收结果未确认",
      cancelled: "已取消"
    };

    const chipColor =
      phase === "failed"
        ? "rose"
        : isTerminal && phase !== "cancelled" && phase !== "sent_unconfirmed"
          ? "lime"
          : phase === "cancelled"
            ? "neutral"
            : "blue";

    const stepAuthDone = !["connecting", "negotiating", "awaiting_approval"].includes(phase);
    const stepTransferDone = ["verifying", "completed", "succeeded", "done"].includes(phase);
    const stepAckDone = ["completed", "succeeded", "done"].includes(phase);

    return (
      <div
        key={`${status.direction}-${idx}`}
        className={cx(
          "flex flex-col gap-3 rounded-3xl border p-4 shadow-card",
          phase === "failed"
            ? "border-border-error-default bg-background-primary-default"
            : "border-border-button-default bg-background-primary-default"
        )}
      >
        <div className="flex items-start justify-between gap-2">
          <div className="flex min-w-0 items-center gap-2.5">
            <span
              className={cx(
                "inline-flex size-9 shrink-0 items-center justify-center rounded-xl",
                isSend
                  ? "bg-accent-500/15 text-accent-500"
                  : "bg-status-lime-background text-status-lime-text"
              )}
            >
              {isSend ? (
                <RiArrowUpLine className="size-4" aria-hidden />
              ) : (
                <RiDownload2Line className="size-4" aria-hidden />
              )}
            </span>
            <div className="min-w-0">
              <div className="truncate text-body-medium text-text-primary">
                {titleMap[phase] ?? status.message}
              </div>
              <div
                className="truncate text-caption-1-medium text-text-secondary"
                title={status.root_name ?? undefined}
              >
                {status.root_name ?? status.message}
              </div>
            </div>
          </div>
          <Chip variant="caption" color={chipColor} className="rounded-full px-2">
            {speed != null && speed > 0 && !isTerminal
              ? `${formatBytes(speed)}/s${eta ? ` · 剩 ${eta}` : ""}`
              : status.total_bytes > 0 && !isTerminal
                ? `${percent}%`
                : isSend
                  ? "发送"
                  : "接收"}
          </Chip>
        </div>

        {status.total_bytes > 0 && (
          <div className="flex flex-col gap-2.5 rounded-2xl bg-background-secondary-default p-3">
            <div className="flex items-center justify-between text-caption-1-medium text-text-secondary tabular-nums">
              <span>
                {formatBytes(status.bytes_transferred)} / {formatBytes(status.total_bytes)}
              </span>
              <span className="text-text-primary">{percent}%</span>
            </div>
            <div className="h-1.5 w-full overflow-hidden rounded-full bg-background-tertiary-default">
              <div
                className={cx(
                  "h-full rounded-full transition-[width] duration-200 ease-out",
                  phase === "failed"
                    ? "bg-status-rose-text"
                    : isSend
                      ? "bg-accent-500"
                      : "bg-status-lime-text"
                )}
                style={{ width: `${percent}%` }}
              />
            </div>

            {/* 3-Step Protocol Ack indicator (from Muse Studio prototype) */}
            {isSend && phase !== "failed" && phase !== "cancelled" && (
              <div className="flex flex-wrap items-center gap-1.5 text-[11px] text-text-tertiary">
                <span
                  className={cx(
                    "inline-flex items-center gap-1 rounded-full px-2 py-0.5",
                    stepAuthDone
                      ? "bg-status-lime-background text-status-lime-text"
                      : "bg-background-primary-default text-text-primary"
                  )}
                >
                  {stepAuthDone && <RiCheckLine className="size-3" aria-hidden />}
                  会话认证
                </span>
                <span>→</span>
                <span
                  className={cx(
                    "inline-flex items-center gap-1 rounded-full px-2 py-0.5",
                    stepTransferDone
                      ? "bg-status-lime-background text-status-lime-text"
                      : phase === "transferring"
                        ? "bg-accent-500/15 text-accent-500 font-medium"
                        : "bg-background-primary-default text-text-tertiary"
                  )}
                >
                  {stepTransferDone && <RiCheckLine className="size-3" aria-hidden />}
                  加密帧传输
                </span>
                <span>→</span>
                <span
                  className={cx(
                    "inline-flex items-center gap-1 rounded-full px-2 py-0.5",
                    stepAckDone
                      ? "bg-status-lime-background text-status-lime-text"
                      : phase === "verifying"
                        ? "bg-accent-500/15 text-accent-500 font-medium"
                        : "bg-background-primary-default text-text-tertiary"
                  )}
                >
                  {stepAckDone && <RiCheckLine className="size-3" aria-hidden />}
                  对方校验落盘
                </span>
              </div>
            )}
          </div>
        )}

        {!isTerminal && (
          <div className="flex items-center gap-2">
            {isSend && (
              <Button
                variant="secondary"
                size="small"
                leadingIcon={RiPauseLine}
                disabled={busy === "cancel-transfer"}
                onClick={() => void pauseCurrentTransfer()}
                title="暂停，继续时从断点接着传"
                className="flex-1 rounded-full"
              >
                暂停（保留断点）
              </Button>
            )}
            <Button
              variant="danger"
              size="small"
              leadingIcon={RiCloseLine}
              onClick={() => void cancelCurrentTransfer()}
              className="rounded-full"
            >
              取消
            </Button>
          </div>
        )}
      </div>
    );
  };

  // 主舞台嵌入模式：仅在有待确认/进行中传输时展示高信任卡片，空闲时不堆噪音横幅
  if (section === "activity") {
    if (!pendingPairingRequest && !pendingReceiveOffer && activeStatuses.length === 0) {
      return null;
    }

    return (
      <div className="flex flex-col gap-3">
        {pendingPairingRequest && (
          <div className="flex flex-col gap-3.5 rounded-3xl border border-accent-500/40 bg-background-primary-default p-5 shadow-card">
            <div className="flex items-center justify-between gap-2">
              <Chip variant="caption" color="blue" className="rounded-full px-2.5">
                待确认 · 配对请求
              </Chip>
              <RiShieldKeyholeLine className="size-4 text-accent-500" aria-hidden />
            </div>
            <div>
              <div className="text-headline-medium text-text-primary">
                {pendingPairingRequest.device_name} 请求配对
              </div>
              <p className="mt-1 text-body-2-regular text-text-secondary">
                核对两台设备上的 6 位确认码一致后接受，后续传输将走已认证加密会话。
              </p>
            </div>
            <div
              dir="ltr"
              className="rounded-2xl border border-border-button-default bg-background-secondary-default py-3 text-center font-mono text-title-2-medium tracking-[0.22em] text-text-primary select-text"
            >
              {pendingPairingRequest.pairing_code}
            </div>
            <div className="grid grid-cols-2 gap-2.5">
              <Button
                variant="secondary"
                size="medium"
                onClick={() => void respondPairingRequest(false)}
                className="rounded-full"
              >
                拒绝
              </Button>
              <Button
                variant="primary"
                size="medium"
                disabled={busy === "pair"}
                onClick={() => void respondPairingRequest(true)}
                className="rounded-full"
              >
                接受配对
              </Button>
            </div>
          </div>
        )}

        {pendingReceiveOffer && (
          <div className="flex flex-col gap-3.5 rounded-3xl border border-accent-500/40 bg-background-primary-default p-5 shadow-card">
            <div className="flex items-center justify-between gap-2">
              <Chip variant="caption" color="blue" className="rounded-full px-2.5">
                待确认 · 来件确认
              </Chip>
              <span className="font-mono text-caption-1-medium text-text-tertiary">
                ID: {pendingReceiveOffer.transfer_id.slice(0, 10)}
              </span>
            </div>
            <div className="flex items-start gap-3">
              <span className="inline-flex size-10 shrink-0 items-center justify-center rounded-2xl bg-background-secondary-default text-accent-500">
                <RiInboxArchiveLine className="size-5" aria-hidden />
              </span>
              <div className="min-w-0">
                <div className="text-headline-medium text-text-primary">
                  {pendingReceiveOffer.sender_device_name ?? "未知设备"} 想发送「
                  {pendingReceiveOffer.root_name}」
                </div>
                <p className="mt-0.5 text-body-2-regular text-text-secondary">
                  确认后将写入本机接收目录，并在落盘与 SHA-256 校验通过后向对方返回最终确认。
                </p>
              </div>
            </div>
            <div className="flex items-center justify-between gap-3 rounded-2xl bg-background-secondary-default px-3.5 py-3">
              <div className="min-w-0">
                <div className="truncate text-body-2-medium text-text-primary">
                  {pendingReceiveOffer.file_count} 个文件 · 支持断点续传
                </div>
                <div className="text-caption-1-medium text-status-lime-text">
                  已认证加密通道
                </div>
              </div>
              <span className="shrink-0 font-mono text-body-medium text-text-primary tabular-nums">
                {formatBytes(pendingReceiveOffer.total_bytes)}
              </span>
            </div>
            <div className="grid grid-cols-2 gap-2.5">
              <Button
                variant="secondary"
                size="medium"
                onClick={() => void respondReceiveOffer(false)}
                className="rounded-full"
              >
                拒绝
              </Button>
              <Button
                variant="primary"
                size="medium"
                onClick={() => void respondReceiveOffer(true)}
                className="rounded-full"
              >
                允许接收
              </Button>
            </div>
          </div>
        )}

        {activeStatuses.map((status, idx) => renderStatusCard(status, idx))}
      </div>
    );
  }

  // 右侧控制中心面板模式（control 或 all）
  return (
    <div className="flex min-h-0 flex-1 flex-col">
      {/* Header */}
      <div className="flex shrink-0 items-center justify-between gap-2 border-b border-separator-border px-4 py-3">
        <div className="flex items-center gap-2">
          <strong className="text-body-medium text-text-primary">控制中心</strong>
          {sendQueue.length > 0 && <Counter color="primary">{sendQueue.length}</Counter>}
        </div>
        <CloseButton aria-label="收起面板" onClick={onClose} title="收起面板" />
      </div>

      {/* Segmented control */}
      {control && (
        <div className="shrink-0 px-4 pt-3">
          <SegmentedControl
            aria-label="控制中心视图"
            selectedKeys={[tab]}
            onSelectionChange={(keys) => {
              const first = Array.from(keys)[0];
              if (first === "queue" || first === "policy") setTab(first);
            }}
            className="w-full"
          >
            <SegmentedControlItem id="queue" className="flex-1">
              发送队列 ({sendQueue.length})
            </SegmentedControlItem>
            <SegmentedControlItem id="policy" className="flex-1">
              传输策略
            </SegmentedControlItem>
          </SegmentedControl>
        </div>
      )}

      {/* Scrollable body with BoardUI ScrollFade */}
      <div className="relative flex min-h-0 flex-1 flex-col">
        <div
          onScroll={scrollFade.onScroll}
          className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto overscroll-contain p-4"
        >
          {/* When section === "all" (on Devices/History/Settings views), show live decisions/progress here too */}
          {activity && (
            <>
              {pendingPairingRequest && (
                <div className="flex flex-col gap-2.5 rounded-2xl border border-accent-500/40 bg-background-secondary-default p-3.5">
                  <Chip variant="caption" color="orange" className="w-fit">
                    配对请求
                  </Chip>
                  <div className="text-body-medium text-text-primary">
                    {pendingPairingRequest.device_name}
                  </div>
                  <div
                    dir="ltr"
                    className="rounded-xl border border-border-button-default bg-background-primary-default py-2 text-center font-mono text-headline-medium tracking-[0.2em] text-text-primary"
                  >
                    {pendingPairingRequest.pairing_code}
                  </div>
                  <div className="grid grid-cols-2 gap-2">
                    <Button
                      variant="secondary"
                      size="small"
                      onClick={() => void respondPairingRequest(false)}
                    >
                      拒绝
                    </Button>
                    <Button
                      variant="primary"
                      size="small"
                      disabled={busy === "pair"}
                      onClick={() => void respondPairingRequest(true)}
                    >
                      接受
                    </Button>
                  </div>
                </div>
              )}

              {pendingReceiveOffer && (
                <div className="flex flex-col gap-2.5 rounded-2xl border border-accent-500/40 bg-background-secondary-default p-3.5">
                  <Chip variant="caption" color="orange" className="w-fit">
                    来件确认
                  </Chip>
                  <div className="text-body-medium text-text-primary">
                    {pendingReceiveOffer.sender_device_name ?? "未知设备"} 想发送
                  </div>
                  <div className="text-caption-1-medium text-text-secondary">
                    {pendingReceiveOffer.root_name} · {pendingReceiveOffer.file_count} 个文件 ·{" "}
                    {formatBytes(pendingReceiveOffer.total_bytes)}
                  </div>
                  <div className="grid grid-cols-2 gap-2">
                    <Button
                      variant="secondary"
                      size="small"
                      onClick={() => void respondReceiveOffer(false)}
                    >
                      拒绝
                    </Button>
                    <Button
                      variant="primary"
                      size="small"
                      onClick={() => void respondReceiveOffer(true)}
                    >
                      接收
                    </Button>
                  </div>
                </div>
              )}

              {activeStatuses.map((status, idx) => renderStatusCard(status, idx))}
            </>
          )}

          {/* Queue tab */}
          {control && tab === "queue" && (
            <>
              {sendQueue.length > 0 ? (
                <div className="flex flex-col gap-2.5 rounded-2xl border border-border-button-default bg-background-secondary-default p-3.5">
                  <div className="flex items-center justify-between gap-2">
                    <span className="flex items-center gap-1.5 text-body-medium text-text-primary">
                      <RiTimeLine className="size-4 text-foreground-icon-tertiary" aria-hidden />
                      待发队列 · {sendQueue.length}
                    </span>
                    <Button
                      variant="ghost"
                      size="xs"
                      leadingIcon={RiDeleteBinLine}
                      onClick={clearSendQueue}
                    >
                      清空
                    </Button>
                  </div>

                  <div className="flex flex-col gap-2">
                    {sendQueue.map((entry) => (
                      <div
                        key={entry.id}
                        className="flex items-center gap-2 rounded-xl border border-border-button-default bg-background-primary-default p-2.5"
                      >
                        <Chip
                          variant="caption"
                          color={entry.inFlight ? "blue" : entry.paused ? "yellow" : "neutral"}
                        >
                          {entry.inFlight ? "发送中" : entry.paused ? "已暂停" : "等待"}
                        </Chip>
                        <span
                          className="min-w-0 flex-1 truncate text-body-2-medium text-text-primary"
                          title={entry.pathsText}
                        >
                          {entry.label}
                        </span>
                        {entry.inFlight ? null : entry.paused ? (
                          <Button
                            variant="primary"
                            size="xs"
                            leadingIcon={RiPlayLine}
                            onClick={() => resumeQueuedSendById(entry.id)}
                            title="从断点继续"
                          >
                            继续
                          </Button>
                        ) : (
                          <Button
                            variant="secondary"
                            size="xs"
                            onClick={() => cancelQueuedSend(entry.id)}
                          >
                            移除
                          </Button>
                        )}
                      </div>
                    ))}
                  </div>
                </div>
              ) : (
                <div className="flex flex-col items-center gap-1.5 rounded-2xl border border-dashed border-border-button-default bg-background-secondary-default px-4 py-6 text-center">
                  <RiTimeLine className="size-5 text-foreground-icon-tertiary" aria-hidden />
                  <p className="text-body-medium text-text-primary">没有待发任务</p>
                  <span className="text-caption-1-medium text-text-tertiary">
                    忙线时连续发送的文件会自动排队并在重启后恢复
                  </span>
                </div>
              )}

              <div className="flex flex-col gap-2 rounded-2xl border border-border-button-default bg-background-secondary-default p-3.5">
                <div className="flex items-center gap-1.5 text-body-medium text-text-primary">
                  <RiMacbookLine className="size-4 text-foreground-icon-tertiary" aria-hidden />
                  收发通道状态
                </div>
                <div className="flex items-center justify-between gap-2 text-body-2-regular">
                  <span className="text-text-secondary">发送槽 (Send)</span>
                  <span className="truncate text-body-2-medium text-text-primary">
                    {sendTransferStatus?.message ?? "空闲"}
                  </span>
                </div>
                <div className="flex items-center justify-between gap-2 text-body-2-regular">
                  <span className="text-text-secondary">接收槽 (TCP / iroh)</span>
                  <span className="truncate text-body-2-medium text-status-lime-text">
                    {receiveTransferStatus?.message ?? (snapshot ? "就绪 · 隔离锁" : "未连接宿主")}
                  </span>
                </div>
              </div>
            </>
          )}

          {/* Policy tab */}
          {control && tab === "policy" && (
            <div className="flex flex-col gap-3">
              <div className="flex flex-col gap-2 rounded-2xl border border-border-button-default bg-background-secondary-default p-3.5">
                <span className="text-body-medium text-text-primary">未配对设备接收策略</span>
                <SegmentedControl
                  aria-label="接收策略"
                  selectedKeys={[receivePolicy]}
                  isDisabled={busy !== null}
                  onSelectionChange={(keys) => {
                    const next = Array.from(keys)[0];
                    if (next === "always_ask" || next === "block_all") {
                      void updateReceivePolicy(next);
                    }
                  }}
                  className="w-full"
                >
                  <SegmentedControlItem id="always_ask" className="flex-1">
                    每次询问
                  </SegmentedControlItem>
                  <SegmentedControlItem id="block_all" className="flex-1">
                    全部拒绝
                  </SegmentedControlItem>
                </SegmentedControl>
              </div>

              <div className="flex flex-col gap-2 rounded-2xl border border-border-button-default bg-background-secondary-default p-3.5">
                <Select
                  label="跨网收件 (iroh)"
                  size="sm"
                  isDisabled={!snapshot || busy !== null}
                  selectedKey={snapshot?.iroh_receive_mode ?? "off"}
                  onSelectionChange={(key) => {
                    if (key === "off" || key === "direct" || key === "relay") {
                      void updateIrohReceiveMode(key);
                    }
                  }}
                >
                  <SelectItem id="off">关闭</SelectItem>
                  <SelectItem id="direct">直连打洞</SelectItem>
                  <SelectItem id="relay">公共中继</SelectItem>
                </Select>
                <p className="text-caption-1-medium text-text-tertiary">
                  公共中继仅转发密文，元数据对中继可见；下次开启收件生效。
                </p>
              </div>

              <div className="flex flex-col gap-3 rounded-2xl border border-border-button-default bg-background-secondary-default p-3.5">
                <div className="flex items-center justify-between gap-2">
                  <div className="min-w-0">
                    <div className="text-body-2-medium text-text-primary">按设备归档</div>
                    <div className="text-caption-1-medium text-text-tertiary">
                      按发送方设备名建子目录
                    </div>
                  </div>
                  <Switch
                    aria-label="按设备归档"
                    size="sm"
                    isDisabled={!snapshot || busy !== null}
                    isSelected={snapshot?.organize_receive_by_device ?? false}
                    onChange={(checked) => void updateOrganizeByDevice(checked)}
                  />
                </div>
                <div className="h-px bg-separator-border" />
                <div className="flex items-center justify-between gap-2">
                  <div className="min-w-0">
                    <div className="text-body-2-medium text-text-primary">文本自动复制</div>
                    <div className="text-caption-1-medium text-text-tertiary">
                      收到单条文本后自动进剪贴板
                    </div>
                  </div>
                  <Switch
                    aria-label="文本自动复制"
                    size="sm"
                    isSelected={autoCopyTextSnippets}
                    onChange={(checked) => setTextSnippetAutoCopy(checked)}
                  />
                </div>
              </div>

              <div className="flex flex-col gap-2 rounded-2xl border border-border-button-default bg-background-secondary-default p-3.5">
                <div className="flex items-end gap-2">
                  <Input
                    label="发送限速 (KB/s)"
                    size="small"
                    type="number"
                    value={sendLimitInput}
                    onChange={setSendLimitInput}
                    placeholder="0 表示不限速"
                    className="flex-1"
                  />
                  <Button
                    variant="secondary"
                    size="small"
                    disabled={busy !== null}
                    onClick={() => void saveSendLimit()}
                  >
                    保存
                  </Button>
                </div>
                <p className="text-caption-1-medium text-text-tertiary">0 表示不限速</p>
              </div>

              <Button
                variant="secondary"
                size="small"
                leadingIcon={RiSettings3Line}
                onClick={() => setMode("settings")}
                className="w-full"
              >
                全部设置
              </Button>
            </div>
          )}
        </div>
        <ScrollFade progress={scrollFade.progress} />
      </div>
    </div>
  );
}
