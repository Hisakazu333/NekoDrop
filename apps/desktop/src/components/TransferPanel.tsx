import {
  RiCheckLine, RiDownload2Line, RiFileCopyLine, RiFolderOpenLine, RiInbox2Line, RiShieldCheckLine
} from "@remixicon/react";
import { Button, Chip } from "@/ui/controls";
import { useAppContext } from "../context/AppContext";
import { buildTransferProgressViewModel, formatBytes } from "../transferProgress";
import { copyTextToClipboard } from "../context/helpers";

export function TransferPanel() {
  const {
    receiveSession, receiveStatus, receiveReport, receiveTransferStatus, transferStatus, busy, startReceive, stopReceive,
    copyConnectionCode, setToast, setError, setMode, openPath, pendingReceiveOffer, pendingPairingRequest,
    respondReceiveOffer, respondPairingRequest, cancelCurrentTransfer, transferMetrics
  } = useAppContext();
  const status = receiveTransferStatus ?? (transferStatus?.direction === "receive" ? transferStatus : null);
  const active = status && ["accepted", "auto_accepted", "transferring", "verifying"].includes(status.phase);
  const completed = status?.phase === "completed" && status.file_count > 0;
  const issue = status && ["failed", "cancelled", "blocked", "expired", "declined"].includes(status.phase);
  const progress = status && buildTransferProgressViewModel(status, transferMetrics);
  const resolvedPath = receiveReport?.files[0]?.path;
  const receiveDir = receiveSession?.receive_dir;
  const crossNetworkCode = receiveSession?.irohConnectionCode;
  const startingOrStopping = busy === "receive" || busy === "stop-receive";

  async function copyCrossNetworkCode(code: string) {
    try {
      await copyTextToClipboard(code);
      setToast("已复制跨网收件码");
    } catch (error) {
      setError(error instanceof Error ? error.message : String(error));
    }
  }

  return (
    <aside className="nd-inspector" aria-label="接收端">
      <header className="nd-inspector-heading"><RiDownload2Line aria-hidden /><h2>接收端</h2></header>
      <div className="nd-inspector-scroll tauri-no-drag">
        <section className="nd-inspector-section">
          <div className="nd-receive-row">
            <div><h3>本机收件</h3><span>{receiveSession ? "正在监听" : "已关闭"}</span></div>
            <Button size="small" variant={receiveSession ? "secondary" : "primary"} disabled={startingOrStopping}
              onClick={() => void (receiveSession ? stopReceive() : startReceive())}>
              {receiveSession ? "关闭" : "开启"}
            </Button>
          </div>
          {receiveSession && (
            <>
              <div className="nd-code-actions">
                <Button leadingIcon={RiFileCopyLine} size="small" onClick={() => void copyConnectionCode()}>复制局域网收件码</Button>
                {crossNetworkCode && (
                  <Button leadingIcon={RiFileCopyLine} size="small" onClick={() => void copyCrossNetworkCode(crossNetworkCode)}>复制跨网收件码</Button>
                )}
              </div>
              {receiveDir && (
                <Button variant="ghost" size="small" className="nd-directory" title={receiveDir}
                  leadingIcon={RiFolderOpenLine} onClick={() => void openPath(receiveDir)}>打开接收目录</Button>
              )}
            </>
          )}
        </section>

        {pendingPairingRequest && (
          <section className="nd-inspector-section nd-request" aria-label="配对请求">
            <div className="nd-section-title"><RiShieldCheckLine aria-hidden /><h3>配对请求</h3></div>
            <p>{pendingPairingRequest.device_name}</p>
            <p className="nd-pairing-code" dir="ltr">{pendingPairingRequest.pairing_code}</p>
            <div className="nd-inspector-actions">
              <Button size="small" disabled={busy === "pair"} onClick={() => void respondPairingRequest(false)}>拒绝</Button>
              <Button size="small" variant="primary" disabled={busy === "pair"} onClick={() => void respondPairingRequest(true)}>接受配对</Button>
            </div>
          </section>
        )}

        <section className="nd-inspector-section" aria-label="来件">
          <div className="nd-section-title"><RiInbox2Line aria-hidden /><h3>来件</h3></div>
          {pendingReceiveOffer ? (
            <div className="nd-request">
              <strong>{pendingReceiveOffer.root_name}</strong>
              <p>{pendingReceiveOffer.sender_device_name ?? "未知设备"} · {pendingReceiveOffer.file_count} 项 · {formatBytes(pendingReceiveOffer.total_bytes)}</p>
              {pendingReceiveOffer.files.length > 1 && (
                <ul className="nd-preview-files">{pendingReceiveOffer.files.slice(0, 3).map((file) => (
                  <li title={file.manifest_path} key={file.manifest_path}>{file.manifest_path}</li>
                ))}</ul>
              )}
              <div className="nd-inspector-actions">
                <Button size="small" disabled={busy === "receive"} onClick={() => void respondReceiveOffer(false)}>拒绝</Button>
                <Button variant="primary" size="small" disabled={busy === "receive"} onClick={() => void respondReceiveOffer(true)}>接收</Button>
              </div>
            </div>
          ) : active && progress ? (
            <div className="nd-request" role="status">
              <strong>{progress.message}</strong>
              {progress.currentFileLabel && <p title={progress.currentFileLabel}>{progress.currentFileLabel}</p>}
              <progress aria-label="接收进度" max={100} value={progress.progressPercent} />
              <p>{progress.bytesLabel} · {progress.percentLabel}</p>
              <Button size="small" disabled={busy === "cancel-transfer"} onClick={() => void cancelCurrentTransfer("receive")}>取消接收</Button>
            </div>
          ) : completed ? (
            <div className="nd-request" role="status">
              <strong className="nd-success"><RiCheckLine aria-hidden /> 接收完成</strong>
              <p>{receiveReport ? `${receiveReport.files.length} 个文件已保存` : receiveStatus ?? "文件已保存"}</p>
              {resolvedPath && <Button size="small" onClick={() => void openPath(resolvedPath)}>打开文件</Button>}
            </div>
          ) : issue ? (
            <div className="nd-request" role="status"><Chip color="orange">{status.message}</Chip>
              {progress?.adviceLabel && <p>{progress.adviceLabel}</p>}
            </div>
          ) : <p className="nd-empty-receive">{receiveSession ? "暂无新来件" : "开启本机收件后可接收文件"}</p>}
        </section>
        <Button size="small" variant="ghost" className="nd-receive-settings" onClick={() => setMode("settings")}>收件设置</Button>
      </div>
    </aside>
  );
}
