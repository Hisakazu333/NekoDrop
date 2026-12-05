import { useEffect, useRef, useState } from "react";
import {
  RiCheckLine, RiFileCopyLine, RiFolderOpenLine, RiSettings3Line, RiShieldCheckLine
} from "@remixicon/react";
import { Button, Chip, IconButton, SegmentedControl, SegmentedControlItem, Switch } from "@/ui/controls";
import { useAppContext } from "../context/AppContext";
import { buildTransferProgressViewModel, formatBytes } from "../transferProgress";
import { copyTextToClipboard, lastPathSegment, portFromBindAddr } from "../context/helpers";

const THROTTLE_STEPS = [0, 512, 1024, 2048, 5120, 10240, 20480, 51200] as const;
const THROTTLE_PRESETS = [
  { kbps: 0, label: "不限" },
  { kbps: 2048, label: "2M" },
  { kbps: 10240, label: "10M" },
  { kbps: 51200, label: "50M" }
] as const;

function formatLimitLabel(kbps: number): string {
  if (kbps <= 0) return "不限";
  if (kbps < 1024) return `${kbps} KB/s`;
  const mb = kbps / 1024;
  return `${Number.isInteger(mb) ? mb : mb.toFixed(1)} MB/s`;
}

function closestThrottleStep(kbps: number): number {
  if (kbps <= 0) return 0;
  let bestIndex = 1;
  let bestDiff = Math.abs(THROTTLE_STEPS[1] - kbps);
  for (let i = 2; i < THROTTLE_STEPS.length; i++) {
    const diff = Math.abs(THROTTLE_STEPS[i] - kbps);
    if (diff < bestDiff) {
      bestDiff = diff;
      bestIndex = i;
    }
  }
  return bestIndex;
}

function securityModeLabel(mode: string | null | undefined): string | null {
  if (mode === "authenticated_encrypted_session") return "已认证加密";
  if (mode === "encrypted_session") return "已加密";
  if (mode === "legacy_plain") return "兼容明文";
  return null;
}

export function TransferPanel() {
  const {
    snapshot, receiveSession, receiveStatus, receiveReport, receiveTransferStatus, transferStatus,
    busy, startReceive, stopReceive, copyConnectionCode, setToast, setError, setMode, openPath,
    pendingReceiveOffer, pendingPairingRequest, respondReceiveOffer, respondPairingRequest,
    cancelCurrentTransfer, transferMetrics, updateIrohReceiveMode, autoCopyTextSnippets,
    setTextSnippetAutoCopy, updateOrganizeByDevice, saveSendLimit
  } = useAppContext();

  const [channelTab, setChannelTab] = useState<"lan" | "iroh">("lan");
  const committedLimit = snapshot?.send_limit_kbps ?? 0;
  const [draftLimit, setDraftLimit] = useState(committedLimit);
  const limitCommitTimer = useRef<number | undefined>(undefined);

  useEffect(() => {
    setDraftLimit(committedLimit);
  }, [committedLimit]);

  useEffect(() => {
    return () => {
      if (limitCommitTimer.current !== undefined) window.clearTimeout(limitCommitTimer.current);
    };
  }, []);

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
  const irohLabel = irohMode === "direct" ? "直连" : irohMode === "relay" ? "中继" : "已关闭";
  const throttleStep = closestThrottleStep(draftLimit);
  const throttlePercent = draftLimit <= 0 ? 0 : Math.round((throttleStep / (THROTTLE_STEPS.length - 1)) * 100);
  const securityText = securityModeLabel(receiveReport?.security_mode);

  async function copyCrossNetworkCode(code: string) {
    try {
      await copyTextToClipboard(code);
      setToast("已复制跨网收件码");
    } catch (nextError) {
      setError(nextError instanceof Error ? nextError.message : String(nextError));
    }
  }

  function handleThrottleSlide(stepIndex: number) {
    const nextKbps = THROTTLE_STEPS[stepIndex] ?? 0;
    setDraftLimit(nextKbps);
    if (limitCommitTimer.current !== undefined) window.clearTimeout(limitCommitTimer.current);
    limitCommitTimer.current = window.setTimeout(() => {
      void saveSendLimit(nextKbps);
    }, 180);
  }

  function commitThrottleKbps(nextKbps: number) {
    if (limitCommitTimer.current !== undefined) window.clearTimeout(limitCommitTimer.current);
    setDraftLimit(nextKbps);
    void saveSendLimit(nextKbps);
  }

  return (
    <aside className="nd-inspector" aria-label="接收端">
      <header className="nd-inspector-heading">
        <h2>接收端</h2>
        <IconButton
          variant="ghost"
          size="xs"
          icon={RiSettings3Line}
          aria-label="收件设置"
          title="打开设置"
          onClick={() => setMode("settings")}
        />
      </header>

      <div className="nd-inspector-scroll tauri-no-drag">
        <section className="nd-inspector-section" aria-label="接收通道">
          <div className="nd-inspector-subhead">
            <span className="nd-inspector-kicker">接收通道</span>
            <button
              type="button"
              className="nd-micro-link"
              onClick={() => {
                if (channelTab === "iroh" && crossNetworkCode) void copyCrossNetworkCode(crossNetworkCode);
                else if (receiveSession) void copyConnectionCode();
                else setMode("settings");
              }}
            >
              {receiveSession ? "复制收件码" : "收件设置"}
            </button>
          </div>

          <div className="nd-channel-cards" role="group" aria-label="通道视图切换">
            <button
              type="button"
              className="nd-channel-card"
              aria-pressed={channelTab === "lan"}
              onClick={() => setChannelTab("lan")}
            >
              <strong>局域网</strong>
              <span>{listeningPort ? `:${listeningPort}` : "未开启"}</span>
            </button>
            <button
              type="button"
              className="nd-channel-card"
              aria-pressed={channelTab === "iroh"}
              onClick={() => setChannelTab("iroh")}
            >
              <strong>跨网 iroh</strong>
              <span>{irohLabel}</span>
            </button>
          </div>

          {channelTab === "lan" ? (
            <>
              <p className="text-caption-1-medium text-text-tertiary">
                {receiveSession ? `监听 ${receiveSession.bind_addr}` : "开启本机收件后可接收局域网文件"}
              </p>
              {receiveSession && (
                <div className="nd-code-actions">
                  <Button leadingIcon={RiFileCopyLine} size="small" onClick={() => void copyConnectionCode()}>
                    复制局域网码
                  </Button>
                  {receiveDir && (
                    <Button
                      variant="secondary"
                      size="small"
                      leadingIcon={RiFolderOpenLine}
                      title={receiveDir}
                      onClick={() => void openPath(receiveDir)}
                    >
                      接收目录
                    </Button>
                  )}
                </div>
              )}
            </>
          ) : (
            <>
              <SegmentedControl
                aria-label="跨网收件通道"
                selectedKeys={[irohMode]}
                isDisabled={busy === "receive-policy"}
                onSelectionChange={(keys) => {
                  const next = Array.from(keys)[0];
                  if (next === "off" || next === "direct" || next === "relay") {
                    void updateIrohReceiveMode(next);
                  }
                }}
              >
                <SegmentedControlItem id="off">关闭</SegmentedControlItem>
                <SegmentedControlItem id="direct">直连</SegmentedControlItem>
                <SegmentedControlItem id="relay">中继</SegmentedControlItem>
              </SegmentedControl>
              <p className="text-caption-1-medium text-text-tertiary">
                {irohMode === "relay"
                  ? "中继经 n0 公共中继转发密文，连接元数据对中继可见。"
                  : "直连纯打洞；中继经 n0 公共中继转发密文，连接元数据对中继可见。"}
              </p>
              {crossNetworkCode && (
                <Button leadingIcon={RiFileCopyLine} size="small" onClick={() => void copyCrossNetworkCode(crossNetworkCode)}>
                  复制跨网收件码
                </Button>
              )}
            </>
          )}
        </section>

        <section className="nd-inspector-section" aria-label="传输参数">
          {active && progress && (
            <div className="grid gap-1.5">
              <div className="nd-inspector-subhead">
                <span className="nd-inspector-kicker">正在接收 · {progress.percentLabel}</span>
                <button
                  type="button"
                  className="nd-micro-link"
                  disabled={busy === "cancel-transfer"}
                  onClick={() => void cancelCurrentTransfer("receive")}
                >
                  取消
                </button>
              </div>
              <div className="nd-slider-track" role="status" aria-label="接收进度">
                <div className="nd-slider-fill" style={{ width: `${progress.progressPercent}%` }} />
              </div>
              <p className="truncate text-caption-1-medium text-text-tertiary" title={progress.currentFileLabel ?? undefined}>
                {progress.bytesLabel}{progress.currentFileLabel ? ` · ${progress.currentFileLabel}` : ""}
              </p>
            </div>
          )}

          <div className="nd-inspector-subhead">
            <span className="nd-inspector-kicker">发送限速</span>
            <span className="nd-mono-num text-caption-1-semibold text-text-primary">{formatLimitLabel(draftLimit)}</span>
          </div>

          <div className="nd-slider-wrap">
            <div className="nd-slider-track">
              <div className="nd-slider-fill" style={{ width: `${throttlePercent}%` }} />
            </div>
            <div className="nd-slider-thumb" style={{ left: `${throttlePercent}%` }} />
            <input
              type="range"
              className="nd-slider-range"
              aria-label="发送限速滑块"
              min={0}
              max={THROTTLE_STEPS.length - 1}
              step={1}
              value={throttleStep}
              onChange={(event) => handleThrottleSlide(Number(event.currentTarget.value))}
            />
          </div>

          <div className="nd-preset-row" role="group" aria-label="限速快捷档位">
            {THROTTLE_PRESETS.map((preset) => (
              <button
                type="button"
                key={preset.kbps}
                className="nd-preset-btn"
                aria-pressed={draftLimit === preset.kbps}
                onClick={() => commitThrottleKbps(preset.kbps)}
              >
                {preset.label}
              </button>
            ))}
          </div>
        </section>

        <section className="nd-inspector-section" aria-label="快捷控制">
          <div className="nd-toggle-row">
            <span className="nd-toggle-label">本机收件</span>
            <Switch
              aria-label="本机收件"
              isSelected={Boolean(receiveSession)}
              isDisabled={startingOrStopping}
              onChange={(checked) => void (checked ? startReceive() : stopReceive())}
            />
          </div>

          <div className="nd-toggle-row">
            <span className="nd-toggle-label">自动复制文本</span>
            <Switch
              aria-label="自动复制文本"
              isSelected={autoCopyTextSnippets}
              onChange={setTextSnippetAutoCopy}
            />
          </div>

          <div className="nd-toggle-row">
            <span className="nd-toggle-label">按设备归档</span>
            <Switch
              aria-label="快捷按设备归档"
              isSelected={snapshot?.organize_receive_by_device ?? false}
              onChange={(checked) => void updateOrganizeByDevice(checked)}
            />
          </div>
        </section>

        <section className="nd-inspector-section" aria-label="来件与配对">
          <div className="nd-inspector-subhead">
            <span className="nd-inspector-kicker">来件</span>
            <button type="button" className="nd-micro-link" onClick={() => setMode("transfers")}>
              历史
            </button>
          </div>

          {pendingPairingRequest ? (
            <div className="nd-receive-well" aria-label="配对请求">
              <div className="flex items-center gap-1.5 text-caption-1-semibold text-text-primary">
                <RiShieldCheckLine className="size-4 text-accent-500" aria-hidden />
                <span>{pendingPairingRequest.device_name}</span>
              </div>
              <p className="nd-pairing-code" dir="ltr">{pendingPairingRequest.pairing_code}</p>
              <div className="nd-inspector-actions">
                <Button size="small" variant="secondary" disabled={busy === "pair"} onClick={() => void respondPairingRequest(false)}>拒绝</Button>
                <Button size="small" variant="primary" disabled={busy === "pair"} onClick={() => void respondPairingRequest(true)}>接受配对</Button>
              </div>
            </div>
          ) : pendingReceiveOffer ? (
            <div className="nd-receive-well" aria-label="来件">
              <strong className="text-body-2-medium text-text-primary">{pendingReceiveOffer.root_name}</strong>
              <p className="text-caption-1-medium text-text-secondary">
                {pendingReceiveOffer.sender_device_name ?? "未知设备"} · {pendingReceiveOffer.file_count} 项 · {formatBytes(pendingReceiveOffer.total_bytes)}
              </p>
              {pendingReceiveOffer.resume_summary && pendingReceiveOffer.resume_summary.received_bytes > 0 && (
                <p className="text-caption-1-medium text-accent-500">
                  可续传 {pendingReceiveOffer.resume_summary.resumable_file_count} 项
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
                <Button size="small" variant="secondary" disabled={busy === "receive"} onClick={() => void respondReceiveOffer(false)}>拒绝</Button>
                <Button variant="primary" size="small" disabled={busy === "receive"} onClick={() => void respondReceiveOffer(true)}>接收</Button>
              </div>
            </div>
          ) : completed ? (
            <div className="nd-receive-well" role="status">
              <strong className="nd-success"><RiCheckLine aria-hidden /> 接收完成</strong>
              <p className="text-caption-1-medium text-text-secondary">
                {receiveReport ? `${receiveReport.files.length} 个文件` : receiveStatus ?? "已保存"}
                {securityText ? ` · ${securityText}` : ""}
              </p>
              {resolvedPath && <Button size="small" onClick={() => void openPath(resolvedPath)}>打开文件</Button>}
            </div>
          ) : issue ? (
            <div className="nd-receive-well" role="status">
              <Chip color="orange">{status.message}</Chip>
              {progress?.adviceLabel && <p className="text-caption-1-medium text-text-secondary">{progress.adviceLabel}</p>}
            </div>
          ) : receiveSession ? (
            <div className="nd-receive-well nd-receive-well-idle">
              <div className="flex items-center gap-1.5 text-caption-1-semibold text-text-primary">
                <span className="nd-status-dot" data-state="active" aria-hidden />
                <span>正在等待来件</span>
              </div>
              {receiveDir && (
                <p className="max-w-full truncate text-caption-1-medium text-text-tertiary" title={receiveDir}>
                  保存至 {lastPathSegment(receiveDir)}
                </p>
              )}
              {receiveDir && (
                <Button size="xs" variant="secondary" leadingIcon={RiFolderOpenLine} onClick={() => void openPath(receiveDir)}>
                  打开接收目录
                </Button>
              )}
            </div>
          ) : (
            <div className="nd-receive-well nd-receive-well-idle">
              <p className="text-caption-1-medium text-text-secondary">本机收件未开启</p>
              <Button size="small" variant="primary" disabled={startingOrStopping} onClick={() => void startReceive()}>
                开启本机收件
              </Button>
            </div>
          )}
        </section>
      </div>
    </aside>
  );
}
