import React, { useState } from "react";
import { useAppContext } from "../context/AppContext";
import { Icon } from "./Icon";
import { formatBytes } from "../transferProgress";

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
 * 常驻传输面板（右栏）：来件决策、进行中进度、待发队列。
 * 任何页面都可见——传输状态不再藏进横幅。
 */
export function TransferPanel({ onClose, section = "all" }: TransferPanelProps) {
  const {
    transferStatus,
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
    busy, snapshot, receivePolicy, updateReceivePolicy, updateIrohReceiveMode, updateOrganizeByDevice, autoCopyTextSnippets, setTextSnippetAutoCopy, sendLimitInput, setSendLimitInput, saveSendLimit, setMode
  } = useAppContext();

  const [tab, setTab] = useState<"queue" | "policy">("queue");
  const activity = section !== "control";
  const control = section !== "activity";
  const hasAnything =
    pendingPairingRequest || pendingReceiveOffer || sendQueue.length > 0 || transferStatus;

  return (
    <div className={`tp-root studio-${section}`}>
      {section !== "activity" && <div className="tp-head">
        <strong>控制中心</strong>
        <button aria-label="收起面板" className="icon-btn" onClick={onClose} title="收起面板" type="button">
          <Icon name="x" />
        </button>
      </div>}
      {control && <div className="studio-segments"><button className={tab === "queue" ? "is-active" : ""} onClick={() => setTab("queue")} type="button">发送队列 ({sendQueue.length})</button><button className={tab === "policy" ? "is-active" : ""} onClick={() => setTab("policy")} type="button">传输策略</button></div>}

      <div className="tp-body">
        {/* 配对请求：最高优先级 */}
        {activity && pendingPairingRequest && (
          <div className="tp-card is-decision"><div className="studio-approval-tag"><Icon name="shield" /> 待确认</div>
            <div className="tp-card-title">
              <Icon name="key" /> 配对请求 · {pendingPairingRequest.device_name}
            </div>
            <div className="tp-card-sub">核对两台设备上的确认码一致后接受</div>
            <div className="tp-pair-code">{pendingPairingRequest.pairing_code}</div>
            <div className="tp-actions">
              <button className="btn-mini" onClick={() => respondPairingRequest(false)} type="button">
                拒绝
              </button>
              <button
                className="btn-mini is-primary"
                disabled={busy === "pair"}
                onClick={() => respondPairingRequest(true)}
                type="button"
              >
                接受
              </button>
            </div>
          </div>
        )}

        {/* 来件决策 */}
        {activity && pendingReceiveOffer && (
          <div className="tp-card is-decision"><div className="studio-approval-tag"><Icon name="inbox" /> 来件确认</div>
            <div className="tp-card-title">
              <Icon name="upload" /> {pendingReceiveOffer.sender_device_name ?? "未知设备"} 想发送
            </div>
            <div className="tp-card-sub">
              {pendingReceiveOffer.root_name} · {pendingReceiveOffer.file_count} 个文件 ·{" "}
              {formatBytes(pendingReceiveOffer.total_bytes)}
            </div>
            <div className="tp-actions">
              <button className="btn-mini" onClick={() => respondReceiveOffer(false)} type="button">
                拒绝
              </button>
              <button
                className="btn-mini is-primary"
                onClick={() => respondReceiveOffer(true)}
                type="button"
              >
                接收
              </button>
            </div>
          </div>
        )}

        {/* 进行中的传输 */}
        {activity && (() => {
          if (!transferStatus) return null;
          const phase = transferStatus.phase;
          if (phase === "listening" || phase === "idle") return null;
          const isSend = transferStatus.direction === "send";
          const percent = Math.max(0, Math.min(100, Math.round((transferStatus.progress ?? 0) * 100)));
          const speed = transferMetrics.speedBytesPerSecond;
          const eta = formatEta(transferMetrics.etaSeconds);
          const isTerminal =
            ["done", "succeeded", "completed", "sent_unconfirmed", "failed", "cancelled", "declined", "expired", "closed", "blocked"].includes(phase);
          const titleMap: Record<string, string> = {
            awaiting_approval: isSend ? "等待对方确认" : "等待本机确认",
            connecting: "连接中",
            negotiating: "协商加密会话",
            transferring: isSend ? "正在发送" : "正在接收",
            verifying: "校验完整性",
            done: isSend ? "发送完成" : "接收完成",
            succeeded: isSend ? "发送完成" : "接收完成",
            failed: isSend ? "发送失败" : "接收失败",
            completed: isSend ? "已发送 · 接收结果未确认" : "接收完成",
            sent_unconfirmed: "已发送 · 接收结果未确认",
            cancelled: "已取消"
          };
          return (
            <div className={`tp-card ${phase === "failed" ? "is-failed" : isTerminal ? "is-done" : ""}`}>
              <div className="tp-card-title">
                <Icon name={isSend ? "arrow-up" : "upload"} />
                {titleMap[phase] ?? transferStatus.message}
              </div>
              <div className="tp-card-sub" title={transferStatus.root_name ?? undefined}>
                {transferStatus.root_name ?? transferStatus.message}
              </div>
              {transferStatus.total_bytes > 0 && (
                <>
                  <div className="tp-progress">
                    <i style={{ width: `${percent}%` }} />
                  </div>
                  <div className="tp-card-sub">
                    {formatBytes(transferStatus.bytes_transferred)} / {formatBytes(transferStatus.total_bytes)}
                    {speed != null && speed > 0 && <> · {formatBytes(speed)}/s{eta ? ` · 剩 ${eta}` : ""}</>}
                  </div>
                </>
              )}
              {!isTerminal && (
                <div className="tp-actions">
                  {isSend && (
                    <button
                      className="btn-mini"
                      disabled={busy === "cancel-transfer"}
                      onClick={() => void pauseCurrentTransfer()}
                      title="暂停，继续时从断点接着传"
                      type="button"
                    >
                      暂停
                    </button>
                  )}
                  <button className="btn-mini is-danger" onClick={cancelCurrentTransfer} type="button">
                    取消
                  </button>
                </div>
              )}
            </div>
          );
        })()}

        {/* 待发队列 */}
        {control && tab === "queue" && sendQueue.length > 0 && (
          <div className="tp-card">
            <div className="tp-card-title">
              <Icon name="clock" /> 队列 · {sendQueue.length} 项
              <button
                className="btn-mini is-danger tp-clear"
                onClick={clearSendQueue}
                type="button"
              >
                清空
              </button>
            </div>
            <div className="tp-queue">
              {sendQueue.map((entry) => (
                <div className="tp-queue-row" key={entry.id}>
                  <span className={`tp-queue-state ${entry.paused ? "is-paused" : ""}`}>
                    {entry.paused ? "已暂停" : "等待"}
                  </span>
                  <span className="tp-queue-label" title={entry.pathsText}>
                    {entry.label}
                  </span>
                  {entry.paused ? (
                    <button
                      className="btn-mini is-primary"
                      onClick={() => resumeQueuedSendById(entry.id)}
                      title="从断点继续"
                      type="button"
                    >
                      继续
                    </button>
                  ) : (
                    <button className="btn-mini" onClick={() => cancelQueuedSend(entry.id)} type="button">
                      移除
                    </button>
                  )}
                </div>
              ))}
            </div>
          </div>
        )}

        {control && tab === "queue" && sendQueue.length === 0 && <div className="tp-empty"><Icon name="clock" /><p>没有待发任务</p><span>添加文件后会在这里显示队列。</span></div>}
        {control && tab === "queue" && <div className="tp-card"><div className="tp-card-title"><Icon name="devices" /> 通道状态</div><div className="studio-channel-row"><span>收件</span><strong>{snapshot ? "见顶部收件状态" : "未连接宿主"}</strong></div><div className="studio-channel-row"><span>当前传输</span><strong>{transferStatus ? transferStatus.message : "空闲"}</strong></div></div>}
        {control && tab === "policy" && <div className="studio-policy">
          <div className="tp-card"><strong>接收策略</strong><div className="studio-segments">{(["always_ask", "block_all"] as const).map(policy => <button key={policy} className={receivePolicy === policy ? "is-active" : ""} disabled={busy !== null} onClick={() => void updateReceivePolicy(policy)} type="button">{policy === "always_ask" ? "每次询问" : "阻止"}</button>)}</div></div>
          <div className="tp-card"><strong>跨网收件 (iroh)</strong><select value={snapshot?.iroh_receive_mode ?? "off"} disabled={!snapshot || busy !== null} onChange={event => void updateIrohReceiveMode(event.target.value as "off" | "direct" | "relay")}><option value="off">关闭</option><option value="direct">直连打洞</option><option value="relay">公共中继</option></select><small>公共中继仅转发密文，元数据对中继可见；下次开启收件生效。</small></div>
          <div className="tp-card"><label className="studio-channel-row"><span>按设备归档</span><input type="checkbox" checked={snapshot?.organize_receive_by_device ?? false} disabled={!snapshot || busy !== null} onChange={e => void updateOrganizeByDevice(e.target.checked)} /></label><label className="studio-channel-row"><span>文本自动复制</span><input type="checkbox" checked={autoCopyTextSnippets} onChange={e => setTextSnippetAutoCopy(e.target.checked)} /></label></div>
          <div className="tp-card"><strong>发送限速 (KB/s)</strong><div className="studio-limit"><input type="number" min={0} max={1000000} value={sendLimitInput} onChange={e => setSendLimitInput(e.target.value)} /><button className="btn-mini" disabled={busy !== null} onClick={() => void saveSendLimit()} type="button">保存</button></div><small>0 表示不限速</small></div><button className="btn-mini" onClick={() => setMode("settings")} type="button"><Icon name="settings" /> 全部设置</button>
        </div>}
        {activity && !hasAnything && (
          <div className="tp-empty">
            <Icon name="check" />
            <p>没有进行中的传输</p>
            <span>拖文件到主页设备行，或在底部输入框发文本</span>
          </div>
        )}
      </div>
    </div>
  );
}
