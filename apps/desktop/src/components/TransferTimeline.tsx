import { RiFile3Line, RiHistoryLine, RiPauseLine, RiPlayLine, RiSendPlaneLine } from "@remixicon/react";
import { Button, CloseButton } from "@/ui/controls";
import { useAppContext } from "../context/AppContext";
import { buildTransferProgressViewModel } from "../transferProgress";

export function TransferTimeline() {
  const {
    sendTransferStatus, transferStatus, transferMetrics, sendQueue, transfers, clearSendQueue,
    resumeQueuedSendById, cancelQueuedSend, pauseCurrentTransfer, cancelCurrentTransfer, resendTransfer,
    setMode, busy
  } = useAppContext();
  const status = sendTransferStatus ?? (transferStatus?.direction === "send" ? transferStatus : null);
  const active = status && !["completed", "sent_unconfirmed", "failed", "cancelled", "closed", "idle", "declined", "expired", "blocked"].includes(status.phase);
  const progress = status && buildTransferProgressViewModel(status, transferMetrics);
  const latest = transfers.find((item) => item.direction === "send" && ["failed", "cancelled"].includes(item.status));

  return (
    <section className="nd-timeline" aria-label="发送队列">
      <span className="nd-timeline-label">
        <RiSendPlaneLine aria-hidden />
        <span>发送队列</span>
        <span className="nd-mono-num">{sendQueue.length}</span>
      </span>

      <div className="nd-timeline-track tauri-no-drag">
        {status && progress && (
          <article className="nd-queue-clip nd-queue-active">
            <strong title={progress.rootName}>{progress.title}</strong>
            <small title={progress.rootName}>{progress.rootName}</small>
            {active && <progress max={100} value={progress.progressPercent} aria-label="发送进度" />}
            {active ? (
              <div className="nd-queue-actions">
                <Button size="xs" leadingIcon={RiPauseLine} disabled={busy === "cancel-transfer"} onClick={() => void pauseCurrentTransfer()}>暂停</Button>
                <CloseButton size="xs" aria-label="取消发送" onClick={() => void cancelCurrentTransfer("send")} />
              </div>
            ) : status.phase === "failed" && latest && (
              <Button size="xs" onClick={() => void resendTransfer(latest)}>重试</Button>
            )}
          </article>
        )}
        {sendQueue.map((entry) => (
          <article className="nd-queue-clip" key={entry.id}>
            <RiFile3Line aria-hidden />
            <strong title={entry.pathsText}>{entry.label}</strong>
            <small>{entry.inFlight ? "发送中" : entry.paused ? "已暂停" : "排队中"}</small>
            {entry.paused && <Button size="xs" leadingIcon={RiPlayLine} onClick={() => resumeQueuedSendById(entry.id)}>继续</Button>}
            {!entry.inFlight && <CloseButton size="xs" aria-label={`移除 ${entry.label}`} onClick={() => cancelQueuedSend(entry.id)} />}
          </article>
        ))}
        {!status && sendQueue.length === 0 && <span className="nd-empty-track">暂无排队任务</span>}
      </div>

      <div className="nd-timeline-end">
        {sendQueue.some((entry) => !entry.inFlight) && (
          <Button variant="ghost" size="xs" onClick={clearSendQueue}>清空</Button>
        )}
        <Button variant="ghost" size="xs" leadingIcon={RiHistoryLine} onClick={() => setMode("transfers")}>历史</Button>
      </div>
    </section>
  );
}
