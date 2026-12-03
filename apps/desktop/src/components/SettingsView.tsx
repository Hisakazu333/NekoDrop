import React from "react";
import {
  RiFileCopyLine,
  RiFolder3Line,
  RiPlugLine,
  RiDownloadCloud2Line,
  RiShieldCheckLine
} from "@remixicon/react";
import { Button, ButtonLink } from "@/components/base/buttons/button";
import { Chip } from "@/components/base/badges/chip";
import { Input } from "@/components/base/input/input";
import {
  SegmentedControl,
  SegmentedControlItem
} from "@/components/base/segmented-control/segmented-control";
import { Switch } from "@/components/base/switch/switch";
import { ScrollFade, useScrollFade } from "@/components/foundations/scroll-fade/scroll-fade";
import { useAppContext } from "../context/AppContext";
import { copyTextToClipboard } from "../context/helpers";

/**
 * 设置页（BoardUI 语义化表单卡片 + SegmentedControl + Switch + Input + Button）。
 */
export function SettingsView() {
  const {
    snapshot,
    receiveDir,
    chooseReceiveDir,
    bindPort,
    setBindPort,
    saveReceiveDir,
    saveReceivePort,
    receivePolicy,
    updateReceivePolicy,
    deviceNameInput,
    setDeviceNameInput,
    saveDeviceName,
    appearance,
    setAppearance,
    localBridgeStatus,
    runLocalBridgeSelfCheck,
    localBridgeAuthorizationCode,
    setLocalBridgeAuthorizationCode,
    confirmLocalBridgeAuthorization,
    localBridgePendingActions,
    localBridgeAuthorizations,
    revokeLocalBridgeAuthorization,
    pruneLocalBridgeAuthorizations,
    autoCopyTextSnippets,
    setTextSnippetAutoCopy,
    sendLimitInput,
    setSendLimitInput,
    saveSendLimit,
    updateOrganizeByDevice,
    updateIrohReceiveMode,
    updateInfo,
    receiveSession,
    setToast,
    setError,
    setMode,
    busy
  } = useAppContext();

  const scrollFade = useScrollFade();
  const irohMode =
    snapshot?.iroh_receive_mode === "direct" || snapshot?.iroh_receive_mode === "relay"
      ? snapshot.iroh_receive_mode
      : "off";

  return (
    <div className="relative flex min-h-0 flex-1 flex-col">
      <div
        onScroll={scrollFade.onScroll}
        className="flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto overscroll-contain px-6 py-5"
      >
        <div className="flex flex-col gap-1">
          <h2 className="text-title-2-medium text-text-primary">设置</h2>
          <p className="text-body-2-regular text-text-secondary">接收、本机身份与本地桥</p>
        </div>

        {/* Receive Settings */}
        <section className="flex flex-col gap-2.5">
          <h3 className="text-body-medium text-text-primary">接收设置</h3>
          <div className="flex flex-col divide-y divide-separator-border rounded-2xl border border-border-button-default bg-background-secondary-default">
            {receiveSession && (
              <>
                <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
                  <div className="min-w-0">
                    <div className="text-body-2-medium text-text-primary">局域网连接码</div>
                    <div className="text-caption-1-medium text-text-tertiary">
                      同网设备输入此码发送
                    </div>
                  </div>
                  <div className="flex min-w-0 items-center gap-2">
                    <code
                      dir="ltr"
                      title={receiveSession.connection_code}
                      className="max-w-[220px] truncate rounded-lg bg-background-tertiary-default px-2.5 py-1 font-mono text-caption-1-medium text-text-primary select-text"
                    >
                      {receiveSession.connection_code}
                    </code>
                    <Button
                      variant="secondary"
                      size="xs"
                      leadingIcon={RiFileCopyLine}
                      onClick={() =>
                        void copyTextToClipboard(receiveSession.connection_code)
                          .then(() => setToast?.("连接码已复制"))
                          .catch(() => setError?.("剪贴板不可用"))
                      }
                    >
                      复制
                    </Button>
                  </div>
                </div>

                {receiveSession.irohConnectionCode && (
                  <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
                    <div className="min-w-0">
                      <div className="text-body-2-medium text-text-primary">跨网连接码</div>
                      <div className="text-caption-1-medium text-text-tertiary">
                        不同网络也能发到这台电脑（iroh）
                      </div>
                    </div>
                    <div className="flex min-w-0 items-center gap-2">
                      <code
                        dir="ltr"
                        title={receiveSession.irohConnectionCode}
                        className="max-w-[220px] truncate rounded-lg bg-background-tertiary-default px-2.5 py-1 font-mono text-caption-1-medium text-text-primary select-text"
                      >
                        {receiveSession.irohConnectionCode}
                      </code>
                      <Button
                        variant="secondary"
                        size="xs"
                        leadingIcon={RiFileCopyLine}
                        onClick={() =>
                          void copyTextToClipboard(receiveSession.irohConnectionCode ?? "")
                            .then(() => setToast?.("跨网连接码已复制"))
                            .catch(() => setError?.("剪贴板不可用"))
                        }
                      >
                        复制
                      </Button>
                    </div>
                  </div>
                )}
              </>
            )}

            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div className="min-w-0">
                <div className="text-body-2-medium text-text-primary">跨网收件</div>
                <div className="text-caption-1-medium text-text-tertiary">
                  中继模式经 n0 公共中继转发密文，元数据对中继可见
                </div>
              </div>
              <SegmentedControl
                aria-label="跨网收件模式"
                selectedKeys={[irohMode]}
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
            </div>

            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div className="min-w-0">
                <div className="text-body-2-medium text-text-primary">接收目录</div>
                <div className="max-w-[320px] truncate text-caption-1-medium text-text-tertiary" title={receiveDir}>
                  {receiveDir}
                </div>
              </div>
              <div className="flex items-center gap-2">
                <Button
                  variant="secondary"
                  size="xs"
                  leadingIcon={RiFolder3Line}
                  disabled={busy === "pick-receive"}
                  onClick={() => void chooseReceiveDir()}
                >
                  更改
                </Button>
                <Button
                  variant="primary"
                  size="xs"
                  disabled={receiveDir === snapshot?.receive_dir || busy === "pick-receive"}
                  onClick={() => void saveReceiveDir()}
                >
                  保存
                </Button>
              </div>
            </div>

            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div className="min-w-0">
                <div className="text-body-2-medium text-text-primary">监听端口</div>
                <div className="text-caption-1-medium text-text-tertiary">被占用时自动向后寻找</div>
              </div>
              <Input
                id="bind-port"
                aria-label="监听端口"
                size="small"
                value={bindPort}
                onChange={setBindPort}
                onBlur={() => {
                  if (bindPort.trim() && bindPort.trim() !== String(snapshot?.receive_port ?? "")) {
                    void saveReceivePort();
                  }
                }}
                className="w-[120px]"
              />
            </div>

            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div className="min-w-0">
                <div className="text-body-2-medium text-text-primary">按设备归档</div>
                <div className="text-caption-1-medium text-text-tertiary">
                  收到的文件放入「接收目录/设备名/」
                </div>
              </div>
              <Switch
                aria-label="按设备归档"
                size="sm"
                isSelected={snapshot?.organize_receive_by_device ?? false}
                onChange={(checked) => void updateOrganizeByDevice(checked)}
              />
            </div>

            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div className="min-w-0">
                <div className="text-body-2-medium text-text-primary">发送限速</div>
                <div className="text-caption-1-medium text-text-tertiary">KB/s，0 = 不限速</div>
              </div>
              <div className="flex items-center gap-2">
                <Input
                  aria-label="发送限速"
                  size="small"
                  inputMode="numeric"
                  value={sendLimitInput}
                  onChange={setSendLimitInput}
                  onBlur={() => void saveSendLimit()}
                  className="w-[120px]"
                />
                <Button variant="secondary" size="xs" onClick={() => void saveSendLimit()}>
                  保存
                </Button>
              </div>
            </div>

            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div className="min-w-0">
                <div className="text-body-2-medium text-text-primary">未配对设备发送时</div>
                <div className="text-caption-1-medium text-text-tertiary">可信设备不受此限制</div>
              </div>
              <div id="receive-policy">
                <SegmentedControl
                  aria-label="未配对设备接收策略"
                  selectedKeys={[receivePolicy]}
                  isDisabled={busy === "receive-policy"}
                  onSelectionChange={(keys) => {
                    const next = Array.from(keys)[0];
                    if (next === "always_ask" || next === "block_all") {
                      void updateReceivePolicy(next);
                    }
                  }}
                >
                  <SegmentedControlItem id="always_ask">每次询问</SegmentedControlItem>
                  <SegmentedControlItem id="block_all">全部拒绝</SegmentedControlItem>
                </SegmentedControl>
              </div>
            </div>
          </div>
        </section>

        {/* Local Identity & Appearance */}
        <section className="flex flex-col gap-2.5">
          <h3 className="text-body-medium text-text-primary">本机与外观</h3>
          <div className="flex flex-col divide-y divide-separator-border rounded-2xl border border-border-button-default bg-background-secondary-default">
            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div className="min-w-0">
                <div className="text-body-2-medium text-text-primary">设备名称</div>
                <div className="text-caption-1-medium text-text-tertiary">显示在其他设备的附近列表中</div>
              </div>
              <div className="flex items-center gap-2">
                <Input
                  id="device-name"
                  aria-label="设备名称"
                  size="small"
                  placeholder={snapshot?.device_name ?? "NekoDrop"}
                  value={deviceNameInput}
                  onChange={setDeviceNameInput}
                  className="w-[180px]"
                />
                <Button
                  variant="primary"
                  size="xs"
                  disabled={!deviceNameInput.trim() || deviceNameInput.trim() === snapshot?.device_name}
                  onClick={() => void saveDeviceName()}
                >
                  保存
                </Button>
              </div>
            </div>

            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div className="min-w-0">
                <div className="text-body-2-medium text-text-primary">外观主题</div>
                <div className="text-caption-1-medium text-text-tertiary">使用 BoardUI 语义深浅色系统</div>
              </div>
              <SegmentedControl
                aria-label="外观主题"
                selectedKeys={[appearance]}
                onSelectionChange={(keys) => {
                  const next = Array.from(keys)[0];
                  if (next === "light" || next === "dark") setAppearance(next);
                }}
              >
                <SegmentedControlItem id="light">浅色</SegmentedControlItem>
                <SegmentedControlItem id="dark">深色</SegmentedControlItem>
              </SegmentedControl>
            </div>

            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div className="min-w-0">
                <div className="text-body-2-medium text-text-primary">文本快送自动复制</div>
                <div className="text-caption-1-medium text-text-tertiary">
                  收到文本片段时自动复制到剪贴板
                </div>
              </div>
              <Switch
                aria-label="文本快送自动复制"
                size="sm"
                isSelected={autoCopyTextSnippets}
                onChange={(checked) => setTextSnippetAutoCopy(checked)}
              />
            </div>

            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div className="min-w-0">
                <div className="text-body-2-medium text-text-primary">版本信息</div>
                <div className="text-caption-1-medium text-text-tertiary">
                  Apache-2.0 开源 · Rust + Tauri
                </div>
              </div>
              {updateInfo ? (
                <div className="flex items-center gap-2">
                  <Chip variant="caption" color="lime">
                    新版本 {updateInfo.tagName}
                  </Chip>
                  <ButtonLink
                    variant="primary"
                    size="xs"
                    leadingIcon={RiDownloadCloud2Line}
                    href={updateInfo.url}
                    target="_blank"
                    rel="noopener noreferrer"
                  >
                    前往下载
                  </ButtonLink>
                </div>
              ) : (
                <Chip variant="caption" color="neutral">
                  0.1.1 · 已是最新
                </Chip>
              )}
            </div>
          </div>
        </section>

        {/* Local Bridge */}
        <section className="flex flex-col gap-2.5">
          <div className="flex items-center gap-2">
            <RiPlugLine className="size-4 text-foreground-icon-primary" aria-hidden />
            <h3 className="text-body-medium text-text-primary">本地桥 · 本机应用接入</h3>
          </div>
          <div className="flex flex-col divide-y divide-separator-border rounded-2xl border border-border-button-default bg-background-secondary-default">
            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div className="min-w-0">
                <div className="text-body-2-medium text-text-primary">运行状态</div>
                <div className="text-caption-1-medium text-text-tertiary">localhost 请求入口</div>
              </div>
              <div className="flex items-center gap-2">
                <Chip variant="caption" color={localBridgeStatus?.active ? "lime" : "neutral"}>
                  {localBridgeStatus?.active
                    ? `运行中 · ${localBridgeStatus.bind_host}:${localBridgeStatus.port}`
                    : "未运行"}
                </Chip>
                <Button variant="secondary" size="xs" onClick={() => void runLocalBridgeSelfCheck()}>
                  自检
                </Button>
              </div>
            </div>

            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div className="min-w-0">
                <div className="text-body-2-medium text-text-primary">授权码确认</div>
                <div className="text-caption-1-medium text-text-tertiary">核对请求方展示的确认码</div>
              </div>
              <div className="flex items-center gap-2">
                <Input
                  aria-label="授权码"
                  size="small"
                  placeholder="XXX-XXX"
                  value={localBridgeAuthorizationCode}
                  onChange={setLocalBridgeAuthorizationCode}
                  className="w-[140px]"
                />
                <Button
                  variant="primary"
                  size="xs"
                  leadingIcon={RiShieldCheckLine}
                  disabled={!localBridgeAuthorizationCode.trim()}
                  onClick={() => void confirmLocalBridgeAuthorization()}
                >
                  确认授权
                </Button>
              </div>
            </div>

            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div className="min-w-0">
                <div className="text-body-2-medium text-text-primary">待处理请求</div>
                <div className="text-caption-1-medium text-text-tertiary">外部应用想执行的动作</div>
              </div>
              <div className="flex items-center gap-2">
                <Chip variant="caption" color={localBridgePendingActions.length > 0 ? "orange" : "neutral"}>
                  {localBridgePendingActions.length} 项待确认
                </Chip>
                <Button variant="secondary" size="xs" onClick={() => setMode("send")}>
                  去处理
                </Button>
              </div>
            </div>

            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
              <div className="min-w-0">
                <div className="text-body-2-medium text-text-primary">
                  已授权应用 · {localBridgeAuthorizations.length} 个
                </div>
                <div className="text-caption-1-medium text-text-tertiary">
                  {localBridgeAuthorizations.map((auth) => auth.display_name).join("、") || "无"}
                </div>
              </div>
              <Button variant="secondary" size="xs" onClick={() => void pruneLocalBridgeAuthorizations()}>
                清理过期
              </Button>
            </div>

            {localBridgeAuthorizations.length > 0 && (
              <div className="flex flex-col divide-y divide-separator-border">
                {localBridgeAuthorizations.map((auth) =>
                  auth.scopes.map((scope) => (
                    <div
                      key={`${auth.client_id}-${scope}`}
                      className="flex items-center justify-between gap-3 px-4 py-2.5"
                    >
                      <div className="min-w-0">
                        <div className="truncate text-body-2-medium text-text-primary">
                          {auth.display_name}
                        </div>
                        <div className="truncate text-caption-1-medium text-text-tertiary">
                          <span dir="ltr" className="font-mono">
                            {auth.client_id}
                          </span>{" "}
                          · {scope}
                        </div>
                      </div>
                      <Button
                        variant="danger"
                        size="xs"
                        onClick={() => void revokeLocalBridgeAuthorization(auth, scope)}
                      >
                        撤销
                      </Button>
                    </div>
                  ))
                )}
              </div>
            )}
          </div>
        </section>
      </div>
      <ScrollFade progress={scrollFade.progress} />
    </div>
  );
}
