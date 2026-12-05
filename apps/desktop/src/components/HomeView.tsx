import { useEffect, useId, useState, type FormEvent } from "react";
import {
  RiAddLine, RiArchiveStackLine, RiArrowDownSLine, RiArrowRightSLine,
  RiArrowUpLine, RiFile3Line, RiFolderOpenLine, RiLink, RiMacbookLine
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
    scanStatus, dragActive, busy, sendCurrentTransfer, mode, setMode, t
  } = useAppContext();
  const [text, setText] = useState("");
  const [showBundle, setShowBundle] = useState(false);
  const bundleId = useId();
  const [submitting, setSubmitting] = useState(false);

  useEffect(() => {
    if (mode !== "send") return;
    function onPaste(event: ClipboardEvent) {
      if (event.target instanceof HTMLElement && event.target.closest("input, textarea, [contenteditable]")) return;
      const pasted = event.clipboardData?.getData("text/plain");
      if (!pasted?.trim()) return;
      event.preventDefault();
      setText((draft) => draft || pasted);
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
    ? t(hasTarget ? "发送到连接码" : "填写对方连接码")
    : (targetName ? t("发送给 {name}", { name: targetName }) : t("选择接收设备"));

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
      <div className="nd-target-bar tauri-no-drag">
        <div className="nd-target-row" role="group" aria-label={t("选择接收设备")}>
          <span className="nd-target-label">{t("发送至")}</span>
          {readyDevices.map((device) => {
            const name = trusted.get(device.id)?.alias || device.name;
            const selected = !byCode && selectedDevice?.id === device.id;
            return (
              <button
                type="button"
                key={device.id}
                data-device-drop-id={device.id}
                aria-pressed={selected}
                title={t("拖到这里，松手即发给 {name}", { name })}
                className={cx("nd-device-pill", dragActive && "is-drop-hint")}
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
              className="nd-device-pill"
              onClick={() => selectDeviceCard(selectedDevice.id)}
            >
              <span className="nd-status-dot" data-state="idle" aria-hidden />
              <span>{targetName}</span>
              <small>{t("上次地址")}</small>
            </button>
          )}

          {readyDevices.length === 0 && !selectedDevice && (
            <button
              type="button"
              className="nd-device-pill nd-target-action"
              title={t("前往「设备」页扫描局域网并输入配对码")}
              onClick={() => setMode("devices")}
            >
              <RiMacbookLine className="nd-target-icon" aria-hidden />
              <span>
                {nearbyDevices.length > 0
                  ? t("配对附近 {count} 台设备", { count: nearbyDevices.length })
                  : t("配对局域网设备")}
              </span>
              <RiArrowRightSLine className="nd-target-chevron" aria-hidden />
            </button>
          )}

          <button
            type="button"
            aria-pressed={byCode}
            aria-expanded={byCode}
            className="nd-device-pill nd-target-action"
            title={t("粘贴对方的局域网或跨网收件码，或 IP:端口")}
            onClick={() => changeTargetMode(byCode ? "device" : "code")}
          >
            <RiLink className="nd-target-icon" aria-hidden />
            <span>{t("粘贴连接码")}</span>
            <RiArrowDownSLine className={cx("nd-target-chevron", byCode && "is-open")} aria-hidden />
          </button>

          {!hasTarget && !byCode && (
            <span className="nd-target-hint">{t("先选设备或粘贴对方连接码")}</span>
          )}
        </div>

        {byCode && (
          <div className="nd-code-inline">
            <div className="nd-code-inline-row">
              <Input
                autoFocus
                aria-label={t("对方连接码")}
                leadingIcon={RiLink}
                placeholder={t("粘贴对方的收件码（nekodrop-v1;…）或 IP:端口")}
                dir="ltr"
                value={connectionCode}
                onChange={setConnectionCode}
              />
              <CloseButton
                size="small"
                aria-label={t("收起连接码")}
                title={t("收起连接码")}
                onClick={() => changeTargetMode("device")}
              />
            </div>
            <p className="nd-inline-help">{t("对方在右侧「接收端」开启收件后即可复制收件码")}</p>
          </div>
        )}
      </div>

      <div className={cx("nd-drop-area", dragActive && "is-drop-hint")}>
        {selectedPaths.length === 0 && !manualPaths.trim() ? (
          <>
            <h1>{t(dragActive ? "松开以添加文件" : "拖放文件或文件夹")}</h1>
            <p className="nd-drop-sub">{t("支持整目录直传，或直接在下方输入文本按 ⌘↩ 发送")}</p>
            <div className="nd-stage-actions">
              <Button variant="primary" leadingIcon={RiAddLine} onClick={() => void pickFiles()} disabled={preparing}>
                {t("选择文件")}
              </Button>
              <Button variant="secondary" leadingIcon={RiFolderOpenLine} onClick={() => void pickFolders()} disabled={preparing}>
                {t("选择文件夹")}
              </Button>
            </div>
          </>
        ) : (
          <div className="nd-draft">
            <div className="nd-draft-heading">
              <div>
                <h1>{t("待发送文件")}</h1>
                <p role="status">
                  {scanStatus ? t("正在准备 · {count} 个文件", { count: scanStatus.files_found })
                    : preparing ? t("正在准备…")
                    : plan ? t("{count} 个文件 · {size}", { count: plan.file_count, size: formatBytes(plan.total_bytes) })
                    : t("{count} 个路径", { count: selectedPaths.length })}
                </p>
              </div>
              <Button size="xs" variant="secondary" onClick={clearQueue} disabled={preparing}>{t("清空")}</Button>
            </div>
            <ul aria-label={t("待发送文件")}>
              {selectedPaths.map((path) => (
                <li key={path}>
                  <RiFile3Line aria-hidden />
                  <span title={path}>{lastPathSegment(path)}</span>
                  <CloseButton size="xs" aria-label={t("移除 {name}", { name: lastPathSegment(path) })} onClick={() => removePath(path)} disabled={preparing} />
                </li>
              ))}
            </ul>
            <div className="nd-stage-actions">
              <Button leadingIcon={RiAddLine} size="small" onClick={() => void pickFiles()} disabled={preparing}>{t("添加文件")}</Button>
              <Button leadingIcon={RiFolderOpenLine} size="small" variant="secondary" onClick={() => void pickFolders()} disabled={preparing}>{t("添加文件夹")}</Button>
            </div>
          </div>
        )}
      </div>

      <TransferTimeline />

      {showBundle && <BundleComposer id={bundleId} disabled={preparing || submitting} onClose={() => setShowBundle(false)} />}

      <div className="nd-composer">
        <button
          type="button"
          className="nd-composer-chip"
          title={t("选择文件加入发送清单")}
          aria-label={t("选择文件")}
          disabled={preparing}
          onClick={() => void pickFiles()}
        >
          <RiAddLine aria-hidden />
          <span>{t("文件")}</span>
        </button>
        <button
          type="button"
          className="nd-composer-chip"
          title={t("将目录打包为资料包（Skill / 会话 / 工作区），对方可在收件箱一键导入")}
          aria-label={t("打包资料包")}
          aria-expanded={showBundle}
          aria-controls={bundleId}
          onClick={() => setShowBundle((open) => !open)}
        >
          <RiArchiveStackLine aria-hidden />
          <span>{t("打包资料包")}</span>
        </button>

        <span className="nd-composer-sep" aria-hidden />

        <TextareaBase
          aria-label={t("发送文本消息")}
          placeholder={t("输入要发送的文本，按 ⌘↩ 直接发送…")}
          className="nd-composer-input"
          rows={1}
          resize="none"
          value={text}
          onChange={(event) => setText(event.currentTarget.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter" && (event.metaKey || event.ctrlKey)) {
              event.preventDefault();
              void send(event);
            }
          }}
        />

        <Button
          className="nd-send-action"
          type="submit"
          leadingIcon={RiArrowUpLine}
          variant="primary"
          disabled={!canSend}
          title={targetLabel}
        >
          {busy === "send"
            ? t("加入队列")
            : hasPayload && !hasTarget
              ? t("先选目标")
              : hasTarget && byCode
                ? t("发至连接码")
                : hasTarget && targetName && !byCode
                  ? t("发送给 {name}", { name: targetName })
                  : t("发送")}
        </Button>
      </div>
    </form>
  );
}

const BUNDLE_TYPES = ["skill", "session", "workspace", "agent_profile", "config_snapshot"] as const;

function BundleComposer({ id, disabled, onClose }: { id: string; disabled: boolean; onClose: () => void }) {
  const {
    manualBundleType, setManualBundleType, manualBundleDisplayName, setManualBundleDisplayName,
    manualBundleSourceApp, setManualBundleSourceApp, manualBundleSourcePath, chooseManualBundleSourceDir,
    createManualBundleForSend, t
  } = useAppContext();
  return (
    <section id={id} className="nd-bundle-tray" aria-label={t("打包资料包")}>
      <div className="nd-bundle-head">
        <div className="nd-bundle-head-copy">
          <strong>{t("打包资料包")}</strong>
          <span className="nd-inline-help">{t("将目录封装为 Skill / 会话 / 工作区资料包，对方可在收件箱一键导入")}</span>
        </div>
        <CloseButton size="xs" aria-label={t("收起资料包")} title={t("收起资料包")} onClick={onClose} />
      </div>
      <div className="nd-bundle-draft">
        <Input size="small" aria-label={t("资料包名称")} placeholder={t("资料包名称")} value={manualBundleDisplayName} onChange={setManualBundleDisplayName} />
        <Input size="small" aria-label={t("来源应用")} placeholder={t("来源应用")} value={manualBundleSourceApp} onChange={setManualBundleSourceApp} />
        <Select aria-label={t("资料包类型")} size="small" selectedKey={manualBundleType} onSelectionChange={setManualBundleType}>
          {BUNDLE_TYPES.map((type) => <SelectItem key={type} id={type}>{type}</SelectItem>)}
        </Select>
        <Button variant="secondary" size="small" title={manualBundleSourcePath} onClick={() => void chooseManualBundleSourceDir()}>
          {manualBundleSourcePath ? lastPathSegment(manualBundleSourcePath) : t("选择来源目录")}
        </Button>
        <Button variant="primary" size="small" disabled={disabled || !manualBundleSourcePath} onClick={() => void createManualBundleForSend()}>
          {t("加入发送清单")}
        </Button>
      </div>
    </section>
  );
}
