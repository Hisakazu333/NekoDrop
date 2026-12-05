import { useState } from "react";
import {
  RiCheckLine, RiFileCopyLine, RiFolderOpenLine, RiShieldCheckLine
} from "@remixicon/react";
import { Button, Chip, SegmentedControl, SegmentedControlItem, Switch } from "@/ui/controls";
import { useAppContext } from "../context/AppContext";
import { buildTransferProgressViewModel, formatBytes } from "../transferProgress";
import { copyTextToClipboard, lastPathSegment, portFromBindAddr } from "../context/helpers";

const THROTTLE_PRESETS = [
  { kbps: 0, label: "不限" },
  { kbps: 2048, label: "2M" },
  { kbps: 10240, label: "10M" },
  { kbps: 51200, label: "50M" }
] as const;

function formatLimitLabel(kbps: number, unlimitedText: string): string {
  if (kbps <= 0) return unlimitedText;
  if (kbps < 1024) return `${kbps} KB/s`;
  const mb = kbps / 1024;
  return `${Number.isInteger(mb) ? mb : mb.toFixed(1)} MB/s`;
}

function securityModeKey(mode: string | null | undefined): string | null {
  if (mode === "authenticated_encrypted_session") return "已认证加密";
  if (mode === "encrypted_session") return "已加密";
  if (mode === "legacy_plain") return "兼容明文";
  return null;
}

export function TransferPanel() {
  const {
    snapshot, receiveSession, receiveStatus, receiveReport, receiveTransferStatus, transferStatus,
    busy, startReceive, stopReceive, copyConnectionCode, setToast, setError, openPath,
    pendingReceiveOffer, pendingPairingRequest, respondReceiveOffer, respondPairingRequest,
    cancelCurrentTransfer, transferMetrics, updateIrohReceiveMode, autoCopyTextSnippets,
    setTextSnippetAutoCopy, updateOrganizeByDevice, saveSendLimit, t
  } = useAppContext();

  const [channelTab, setChannelTab] = useState<"lan" | "iroh">("lan");
  const status = receiveTransferStatus ?? (transferStatus?.direction === "receive" ? transferStatus : null);
  const active = status && ["accepted", "auto_accepted", "transferring", "verifying"].includes(status.phase);
  const completed = status?.phase === "completed" && status.file_count > 0;
  const issue = status && ["failed", "cancelled", "blocked", "expired", "declined"].includes(status.phase);
  const progress = status && buildTransferProgressViewModel(status, transferMetrics);
  const resolvedPath = receiveReport?.files[0]?.path;
  const receiveDir = receiveSession?.receive_dir;
  const crossNetworkCode = receiveSession?.irohConnectionCode;
  const startingOrStopping = busy === "receive" || busy === "stop-receive";
  const listeningPort = receiveSession ? portFromBindAddr(receiveSession.bind_addr) : null;
  const irohMode =
    snapshot?.iroh_receive_mode === "direct" || snapshot?.iroh_receive_mode === "relay"
      ? snapshot.iroh_receive_mode
      : "off";
  const irohLabel = t(irohMode === "direct" ? "直连" : irohMode === "relay" ? "中继" : "已关闭");
  const limitKbps = snapshot?.send_limit_kbps ?? 0;
  const securityKey = securityModeKey(receiveReport?.security_mode);

  async function copyCrossNetworkCode(code: string) {
    try {
      await copyTextToClipboard(code);
      setToast(t("已复制跨网收件码"));
    } catch (nextError) {
      setError(nextError instanceof Error ? nextError.message : String(nextError));
    }
  }

  return (
    <aside className="nd-inspector" aria-label={t("接收端")}>
      <header className="nd-inspector-heading">
        <h2>{t("接收端")}</h2>
        <Switch
          aria-label={t("本机收件")}
          isSelected={Boolean(receiveSession)}
          isDisabled={startingOrStopping}
          onChange={(checked) => void (checked ? startReceive() : stopReceive())}
        />
      </header>

      <div className="nd-inspector-scroll tauri-no-drag">
        <section className="nd-inspector-section" aria-label={t("接收通道")}>
          <div className="nd-channel-cards" role="group" aria-label={t("接收通道")}>
            <button
              type="button"
              className="nd-channel-card"
              aria-pressed={channelTab === "lan"}
              onClick={() => setChannelTab("lan")}
            >
              <strong>{t("局域网")}</strong>
              <span>{listeningPort ? `:${listeningPort}` : t("未开启")}</span>
            </button>
            <button
              type="button"
              className="nd-channel-card"
              aria-pressed={channelTab === "iroh"}
              onClick={() => setChannelTab("iroh")}
            >
              <strong>{t("跨网 iroh")}</strong>
              <span>{irohLabel}</span>
            </button>
          </div>

          {channelTab === "lan" ? (
            <>
              <p className="text-caption-1-medium text-text-tertiary">
                {receiveSession
                  ? t("监听 {addr}", { addr: receiveSession.bind_addr })
                  : t("开启本机收件后可接收局域网文件")}
              </p>
              {receiveSession && (
                <div className="nd-code-actions">
                  <Button leadingIcon={RiFileCopyLine} size="small" onClick={() => void copyConnectionCode()}>
                    {t("复制局域网码")}
                  </Button>
                  {receiveDir && (
                    <Button
                      variant="secondary"
                      size="small"
                      leadingIcon={RiFolderOpenLine}
                      title={receiveDir}
                      onClick={() => void openPath(receiveDir)}
                    >
                      {t("打开目录")}
                    </Button>
                  )}
                </div>
              )}
            </>
          ) : (
            <>
              <SegmentedControl
                aria-label={t("跨网收件")}
                selectedKeys={[irohMode]}
                isDisabled={busy === "receive-policy"}
                onSelectionChange={(keys) => {
                  const next = Array.from(keys)[0];
                  if (next === "off" || next === "direct" || next === "relay") {
                    void updateIrohReceiveMode(next);
                  }
                }}
              >
                <SegmentedControlItem id="off">{t("关闭")}</SegmentedControlItem>
                <SegmentedControlItem id="direct">{t("直连")}</SegmentedControlItem>
                <SegmentedControlItem id="relay">{t("中继")}</SegmentedControlItem>
              </SegmentedControl>
              <p className="text-caption-1-medium text-text-tertiary">
                {t(
                  irohMode === "relay"
                    ? "中继经 n0 公共中继转发密文，连接元数据对中继可见。"
                    : "直连纯打洞；中继经 n0 公共中继转发密文，连接元数据对中继可见。"
                )}
              </p>
              {crossNetworkCode && (
                <Button leadingIcon={RiFileCopyLine} size="small" onClick={() => void copyCrossNetworkCode(crossNetworkCode)}>
                  {t("复制跨网收件码")}
                </Button>
              )}
            </>
          )}
        </section>

        <section className="nd-inspector-section" aria-label={t("来件")}>
          <div className="nd-inspector-subhead">
            <span className="nd-inspector-kicker">{t("来件")}</span>
            {active && progress && (
              <button
                type="button"
                className="nd-micro-link"
                disabled={busy === "cancel-transfer"}
                onClick={() => void cancelCurrentTransfer("receive")}
              >
                {t("取消")}
              </button>
            )}
          </div>

          {pendingPairingRequest ? (
            <div className="nd-receive-card" aria-label={t("接受配对")}>
              <div className="flex items-center gap-1.5 text-caption-1-semibold text-text-primary">
                <RiShieldCheckLine className="size-4 text-accent-500" aria-hidden />
                <span>{pendingPairingRequest.device_name}</span>
              </div>
              <p className="nd-pairing-code" dir="ltr">{pendingPairingRequest.pairing_code}</p>
              <div className="nd-inspector-actions">
                <Button size="small" variant="secondary" disabled={busy === "pair"} onClick={() => void respondPairingRequest(false)}>{t("拒绝")}</Button>
                <Button size="small" variant="primary" disabled={busy === "pair"} onClick={() => void respondPairingRequest(true)}>{t("接受配对")}</Button>
              </div>
            </div>
          ) : pendingReceiveOffer ? (
            <div className="nd-receive-card" aria-label={t("来件")}>
              <strong className="text-body-2-medium text-text-primary">{pendingReceiveOffer.root_name}</strong>
              <p className="text-caption-1-medium text-text-secondary">
                {pendingReceiveOffer.sender_device_name ?? t("未知设备")} · {t("{count} 项", { count: pendingReceiveOffer.file_count })} · {formatBytes(pendingReceiveOffer.total_bytes)}
              </p>
              {pendingReceiveOffer.resume_summary && pendingReceiveOffer.resume_summary.received_bytes > 0 && (
                <p className="text-caption-1-medium text-accent-500">
                  {t("可续传 {count} 项", { count: pendingReceiveOffer.resume_summary.resumable_file_count })}
                </p>
              )}
              {pendingReceiveOffer.files.length > 1 && (
                <ul className="nd-preview-files">
                  {pendingReceiveOffer.files.slice(0, 3).map((file) => (
                    <li title={file.manifest_path} key={file.manifest_path}>{file.manifest_path}</li>
                  ))}
                </ul>
              )}
              <div className="nd-inspector-actions">
                <Button size="small" variant="secondary" disabled={busy === "receive"} onClick={() => void respondReceiveOffer(false)}>{t("拒绝")}</Button>
                <Button variant="primary" size="small" disabled={busy === "receive"} onClick={() => void respondReceiveOffer(true)}>{t("接收")}</Button>
              </div>
            </div>
          ) : active && progress ? (
            <div className="nd-receive-card" role="status">
              <div className="nd-inspector-subhead">
                <span className="text-caption-1-semibold text-text-primary">{progress.message}</span>
                <span className="nd-mono-num text-caption-1-medium text-text-secondary">{progress.percentLabel}</span>
              </div>
              <progress max={100} value={progress.progressPercent} aria-label={t("正在接收 · {percent}", { percent: progress.percentLabel })} />
              <p className="truncate text-caption-1-medium text-text-tertiary" title={progress.currentFileLabel ?? undefined}>
                {progress.bytesLabel}{progress.currentFileLabel ? ` · ${progress.currentFileLabel}` : ""}
              </p>
            </div>
          ) : completed ? (
            <div className="nd-receive-card" role="status">
              <strong className="nd-success"><RiCheckLine aria-hidden /> {t("接收完成")}</strong>
              <p className="text-caption-1-medium text-text-secondary">
                {receiveReport ? t("{count} 个文件", { count: receiveReport.files.length }) : receiveStatus ?? t("已保存")}
                {securityKey ? ` · ${t(securityKey)}` : ""}
              </p>
              {resolvedPath && <Button size="small" onClick={() => void openPath(resolvedPath)}>{t("打开文件")}</Button>}
            </div>
          ) : issue ? (
            <div className="nd-receive-card" role="status">
              <Chip color="orange">{status.message}</Chip>
              {progress?.adviceLabel && <p className="text-caption-1-medium text-text-secondary">{progress.adviceLabel}</p>}
            </div>
          ) : (
            <div className="nd-receive-idle">
              <div className="nd-status-line">
                <span className="nd-status-dot" data-state={receiveSession ? "active" : "idle"} aria-hidden />
                <span>{t(receiveSession ? "等待来件" : "本机收件已关闭")}</span>
              </div>
              {receiveSession && receiveDir && (
                <p className="truncate text-caption-1-medium text-text-tertiary" title={receiveDir}>
                  {t("保存至 {dir}", { dir: lastPathSegment(receiveDir) })}
                </p>
              )}
            </div>
          )}
        </section>

        <section className="nd-inspector-section" aria-label={t("设置")}>
          <div className="nd-toggle-row">
            <span className="nd-toggle-label">{t("自动复制文本")}</span>
            <Switch
              aria-label={t("自动复制文本")}
              isSelected={autoCopyTextSnippets}
              onChange={setTextSnippetAutoCopy}
            />
          </div>

          <div className="nd-toggle-row">
            <span className="nd-toggle-label">{t("按设备归档")}</span>
            <Switch
              aria-label={t("按设备归档")}
              isSelected={snapshot?.organize_receive_by_device ?? false}
              onChange={(checked) => void updateOrganizeByDevice(checked)}
            />
          </div>

          <div className="grid gap-2 pt-1">
            <div className="nd-inspector-subhead">
              <span className="nd-inspector-kicker">{t("发送限速")}</span>
              <span className="nd-mono-num text-caption-1-semibold text-text-primary">
                {formatLimitLabel(limitKbps, t("不限"))}
              </span>
            </div>
            <div className="nd-preset-row" role="group" aria-label={t("发送限速")}>
              {THROTTLE_PRESETS.map((preset) => (
                <button
                  type="button"
                  key={preset.kbps}
                  className="nd-preset-btn"
                  aria-pressed={limitKbps === preset.kbps}
                  onClick={() => void saveSendLimit(preset.kbps)}
                >
                  {preset.kbps === 0 ? t(preset.label) : preset.label}
                </button>
              ))}
            </div>
          </div>
        </section>
      </div>
    </aside>
  );
}
