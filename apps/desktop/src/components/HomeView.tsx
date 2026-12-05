import { useEffect, useId, useState, type FormEvent } from "react";
import {
  RiAddLine, RiArchiveStackLine, RiArrowUpLine, RiFile3Line,
  RiFolderOpenLine, RiLink, RiMacbookLine, RiSpeedUpLine, RiText, RiUploadCloud2Line
} from "@remixicon/react";
import { Button, CloseButton, Input, Select, SelectItem, TextareaBase, cx } from "@/ui/controls";
import { useAppContext } from "../context/AppContext";
import { formatBytes } from "../transferProgress";
import { lastPathSegment } from "../context/helpers";
import { TransferTimeline } from "./TransferTimeline";

export function HomeView() {
  const {
    nearbyDevices, trustedDevices, selectedDevice, selectedPaths, manualPaths,
    connectionCode, connectionCodeOpen, setConnectionCodeOpen, setConnectionCode,
    setSelectedDeviceId, pickFiles, pickFolders, removePath, clearQueue, plan,
    scanStatus, dragActive, busy, sendCurrentTransfer, mode, setMode, snapshot
  } = useAppContext();
  const [text, setText] = useState("");
  const [showText, setShowText] = useState(false);
  const [showBundle, setShowBundle] = useState(false);
  const bundleId = useId();
  const textId = useId();
  const [submitting, setSubmitting] = useState(false);

  useEffect(() => {
    if (mode !== "send") return;
    function onPaste(event: ClipboardEvent) {
      if (event.target instanceof HTMLElement && event.target.closest("input, textarea, [contenteditable]")) return;
      const pasted = event.clipboardData?.getData("text/plain");
      if (!pasted?.trim()) return;
      event.preventDefault();
      setText((draft) => draft || pasted);
      setShowText(true);
    }
    window.addEventListener("paste", onPaste);
    return () => window.removeEventListener("paste", onPaste);
  }, [mode]);

  const trusted = new Map(trustedDevices.map((device) => [device.device_id, device]));
  const readyDevices = nearbyDevices.filter((device) => device.trust_state === "Trusted");
  const targetName = selectedDevice && (trusted.get(selectedDevice.id)?.alias || selectedDevice.name);
  const byCode = connectionCodeOpen;
  const hasPayload = selectedPaths.length > 0 || Boolean(manualPaths.trim() || text.trim());
  const hasTarget = byCode ? Boolean(connectionCode.trim()) : Boolean(selectedDevice);
  const preparing = busy === "scan" || busy === "pick-files" || busy === "pick-folders";
  const canSend = hasPayload && hasTarget && !preparing && !submitting;
  const targetLabel = byCode
    ? (hasTarget ? "发送到连接码" : "填写对方连接码")
    : (targetName ? `发送给 ${targetName}` : "选择接收设备");
  const limitKbps = snapshot?.send_limit_kbps ?? 0;

  function changeTargetMode(nextMode: "device" | "code") {
    setConnectionCodeOpen(nextMode === "code");
    if (nextMode === "code") setSelectedDeviceId(null);
    else setConnectionCode("");
  }

  function selectDeviceCard(deviceId: string) {
    setConnectionCodeOpen(false);
    setConnectionCode("");
    setSelectedDeviceId(deviceId);
  }

  async function send(event: FormEvent) {
    event.preventDefault();
    if (!canSend) return;
    const submittedText = text;
    setSubmitting(true);
    try {
      const result = await sendCurrentTransfer(submittedText.trim() ? submittedText : undefined);
      if (result === "succeeded" || result === "queued") {
        setText((current) => current === submittedText ? "" : current);
      }
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <form className="nd-home" onSubmit={(event) => void send(event)}>
      <section className="nd-stage" aria-label="文件投递区">
        <div className="nd-stage-head">
          <h2>{byCode ? "连接码直发" : targetName ? `发送至 ${targetName}` : "发送文件"}</h2>
          <button type="button" className="nd-stage-peer" onClick={() => setMode("devices")}>
            <span className="nd-status-dot" data-state={nearbyDevices.length > 0 ? "active" : "idle"} aria-hidden />
            <span className="nd-mono-num">{nearbyDevices.length} 台设备在线</span>
          </button>
        </div>

        <div className={cx("nd-drop-well", dragActive && "is-drop-hint")}>
          {selectedPaths.length === 0 && !manualPaths.trim() ? (
            <>
              <div className="nd-drop-icon" aria-hidden="true"><RiUploadCloud2Line /></div>
              <h1>{dragActive ? "松开以添加文件" : "拖放文件或文件夹到此处"}</h1>
              <p className="nd-drop-hint">支持整目录直传，或按 ⌘V 直接粘贴文本片段</p>
              <div className="nd-stage-actions">
                <Button variant="primary" leadingIcon={RiAddLine} onClick={() => void pickFiles()} disabled={preparing}>
                  选择文件
                </Button>
                <Button variant="secondary" leadingIcon={RiFolderOpenLine} onClick={() => void pickFolders()} disabled={preparing}>
                  选择文件夹
                </Button>
              </div>
            </>
          ) : (
            <div className="nd-draft">
              <div className="nd-draft-heading">
                <div>
                  <h1>待发送文件</h1>
                  <p role="status">
                    {scanStatus ? `正在准备 · ${scanStatus.files_found} 个文件`
                      : preparing ? "正在准备…"
                      : plan ? `${plan.file_count} 个文件 · ${formatBytes(plan.total_bytes)}`
                      : `${selectedPaths.length} 个路径`}
                  </p>
                </div>
                <Button size="xs" variant="secondary" onClick={clearQueue} disabled={preparing}>清空</Button>
              </div>
              <ul aria-label="待发送文件">
                {selectedPaths.map((path) => (
                  <li key={path}>
                    <RiFile3Line aria-hidden />
                    <span title={path}>{lastPathSegment(path)}</span>
                    <CloseButton size="xs" aria-label={`移除 ${lastPathSegment(path)}`} onClick={() => removePath(path)} disabled={preparing} />
                  </li>
                ))}
              </ul>
              <div className="nd-stage-actions">
                <Button leadingIcon={RiAddLine} size="small" onClick={() => void pickFiles()} disabled={preparing}>添加文件</Button>
                <Button leadingIcon={RiFolderOpenLine} size="small" variant="secondary" onClick={() => void pickFolders()} disabled={preparing}>添加文件夹</Button>
              </div>
            </div>
          )}
        </div>
      </section>

      <section className="nd-device-section" aria-label="目标设备直发轨道">
        <div className="nd-device-head">
          <strong>直发目标</strong>
          <span>{readyDevices.length} 台可信在线</span>
        </div>

        <div className="nd-device-track tauri-no-drag" role="group" aria-label="可直发设备">
          {readyDevices.map((device) => {
            const name = trusted.get(device.id)?.alias || device.name;
            const selected = !byCode && selectedDevice?.id === device.id;
            return (
              <button
                type="button"
                key={device.id}
                data-device-drop-id={device.id}
                aria-pressed={selected}
                title={`拖到这里，松手即发给 ${name}`}
                className={cx("nd-device-card", dragActive && "is-drop-hint")}
                onClick={() => selectDeviceCard(device.id)}
              >
                <span className="nd-status-dot" data-state="active" aria-hidden />
                <span>{name}</span>
                <small>{device.platform}</small>
              </button>
            );
          })}

          {selectedDevice && !readyDevices.some((device) => device.id === selectedDevice.id) && (
            <button
              type="button"
              aria-pressed={!byCode}
              className="nd-device-card"
              onClick={() => selectDeviceCard(selectedDevice.id)}
            >
              <span className="nd-status-dot" data-state="idle" aria-hidden />
              <span>{targetName}</span>
              <small>上次地址</small>
            </button>
          )}

          {readyDevices.length === 0 && !selectedDevice && (
            <button type="button" className="nd-device-card" onClick={() => setMode("devices")}>
              <RiMacbookLine aria-hidden />
              <span>{nearbyDevices.length > 0 ? `配对附近 ${nearbyDevices.length} 台设备` : "寻找或配对设备"}</span>
            </button>
          )}

          <button
            type="button"
            aria-pressed={byCode}
            className="nd-device-card"
            onClick={() => changeTargetMode("code")}
          >
            <RiLink aria-hidden />
            <span>对方连接码</span>
          </button>
        </div>
      </section>

      <TransferTimeline />

      {(byCode || showText || showBundle) && (
        <div className="nd-dock-tray">
          {byCode && (
            <Input
              aria-label="对方连接码"
              leadingIcon={RiLink}
              placeholder="粘贴对方的收件码或 IP:端口"
              dir="ltr"
              value={connectionCode}
              onChange={setConnectionCode}
            />
          )}
          {showText && (
            <TextareaBase
              id={textId}
              aria-label="发送文本消息"
              placeholder="输入要发送的文本（⌘↩ 发送）"
              className="nd-message"
              rows={2}
              value={text}
              onChange={(event) => setText(event.currentTarget.value)}
              onKeyDown={(event) => {
                if (event.key === "Enter" && (event.metaKey || event.ctrlKey)) {
                  event.preventDefault();
                  void send(event);
                }
              }}
            />
          )}
          {showBundle && <BundleComposer id={bundleId} disabled={preparing || submitting} />}
        </div>
      )}

      <div className="nd-bottom-bar">
        <div className="nd-bottom-left">
          <div className="nd-target-switch" role="group" aria-label="目标模式">
            <button type="button" aria-pressed={!byCode} onClick={() => changeTargetMode("device")}>
              <RiMacbookLine aria-hidden /> 附近设备
            </button>
            <button type="button" aria-pressed={byCode} onClick={() => changeTargetMode("code")}>
              <RiLink aria-hidden /> 连接码
            </button>
          </div>
          <Button
            variant={showText || text.trim() ? "primary" : "secondary"}
            size="small"
            leadingIcon={RiText}
            aria-expanded={showText}
            aria-controls={textId}
            onClick={() => setShowText((open) => !open)}
          >
            {text.trim() ? "编辑文本" : "发送文本"}
          </Button>
          <Button
            variant={showBundle ? "primary" : "secondary"}
            size="small"
            leadingIcon={RiArchiveStackLine}
            aria-expanded={showBundle}
            aria-controls={bundleId}
            onClick={() => setShowBundle((open) => !open)}
          >
            资料包
          </Button>
          <Button
            variant="secondary"
            size="small"
            leadingIcon={RiSpeedUpLine}
            onClick={() => setMode("settings")}
          >
            <span className="nd-mono-num">{limitKbps > 0 ? `${limitKbps} KB/s` : "不限速"}</span>
          </Button>
        </div>

        <div className="nd-bottom-right">
          {selectedPaths.length > 0 || manualPaths.trim() ? (
            <Button variant="secondary" size="small" onClick={clearQueue} disabled={preparing}>
              清空
            </Button>
          ) : (
            <Button variant="secondary" size="small" onClick={() => setMode("devices")}>
              设备
            </Button>
          )}
          <Button
            className="nd-send-action"
            type="submit"
            leadingIcon={RiArrowUpLine}
            variant="primary"
            disabled={!canSend}
            title={targetLabel}
          >
            {busy === "send" ? "加入队列" : hasTarget && targetName && !byCode ? targetLabel : "发送"}
          </Button>
        </div>
      </div>
    </form>
  );
}

const BUNDLE_TYPES = ["skill", "session", "workspace", "agent_profile", "config_snapshot"] as const;

function BundleComposer({ id, disabled }: { id: string; disabled: boolean }) {
  const {
    manualBundleType, setManualBundleType, manualBundleDisplayName, setManualBundleDisplayName,
    manualBundleSourceApp, setManualBundleSourceApp, manualBundleSourcePath, chooseManualBundleSourceDir, createManualBundleForSend
  } = useAppContext();
  return (
    <section id={id} className="nd-bundle-draft" aria-label="从目录打包发送">
      <Input size="small" aria-label="资料包名称" placeholder="资料包名称" value={manualBundleDisplayName} onChange={setManualBundleDisplayName} />
      <Input size="small" aria-label="来源应用" placeholder="来源应用" value={manualBundleSourceApp} onChange={setManualBundleSourceApp} />
      <Select aria-label="资料包类型" size="small" selectedKey={manualBundleType} onSelectionChange={setManualBundleType}>
        {BUNDLE_TYPES.map((type) => <SelectItem key={type} id={type}>{type}</SelectItem>)}
      </Select>
      <Button variant="secondary" size="small" title={manualBundleSourcePath} onClick={() => void chooseManualBundleSourceDir()}>
        {manualBundleSourcePath ? lastPathSegment(manualBundleSourcePath) : "选择来源目录"}
      </Button>
      <Button variant="primary" size="small" disabled={disabled || !manualBundleSourcePath} onClick={() => void createManualBundleForSend()}>
        加入发送清单
      </Button>
    </section>
  );
}
