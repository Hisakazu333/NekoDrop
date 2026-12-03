import React from "react";
import { RiInboxArchiveLine, RiPlugLine, RiFolderZipLine } from "@remixicon/react";
import { Button } from "@/components/base/buttons/button";
import { CloseButton } from "@/components/base/buttons/close-button";
import { Chip } from "@/components/base/badges/chip";
import { Counter } from "@/components/base/badges/counter";
import { ScrollFade, useScrollFade } from "@/components/foundations/scroll-fade/scroll-fade";
import { useAppContext } from "../context/AppContext";
import { bundleStatusLabel, isPendingInboxBundle } from "../bundleState";
import { formatBytes } from "../transferProgress";

interface InboxDrawerProps {
  isOpen: boolean;
  onClose: () => void;
}

/**
 * 收件箱抽屉（BoardUI 语义化浮层 + ScrollFade + Button + Chip）。
 * 集中处理 Local Bridge 待确认请求与收到的 Agent 资料包。
 */
export function InboxDrawer({ isOpen, onClose }: InboxDrawerProps) {
  const {
    localBridgePendingActions,
    stagedBundles,
    respondLocalBridgePendingAction,
    importCurrentStagedBundle,
    rollbackCurrentBundle,
    deleteCurrentStagedBundle,
    busy
  } = useAppContext();
  const scrollFade = useScrollFade();

  if (!isOpen) return null;

  const pendingBundles = stagedBundles.filter(isPendingInboxBundle);
  const historyBundles = stagedBundles.filter((bundle) => !isPendingInboxBundle(bundle)).slice(0, 5);

  return (
    <div className="fixed inset-0 z-50 flex justify-end">
      {/* Backdrop */}
      <div
        role="presentation"
        onClick={onClose}
        className="absolute inset-0 bg-background-full/60 backdrop-blur-xs"
      />

      {/* Drawer panel */}
      <aside
        aria-label="收件箱"
        className="relative z-10 flex h-full w-full max-w-[420px] flex-col rounded-s-3xl border-s border-border-button-default bg-background-primary-default shadow-dropdown"
      >
        <div className="flex shrink-0 items-center justify-between gap-2 border-b border-separator-border px-5 py-4">
          <div className="flex items-center gap-2">
            <RiInboxArchiveLine className="size-5 text-foreground-icon-primary" aria-hidden />
            <h3 className="text-headline-medium text-text-primary">收件箱</h3>
            {localBridgePendingActions.length + pendingBundles.length > 0 && (
              <Counter color="primary">
                {localBridgePendingActions.length + pendingBundles.length}
              </Counter>
            )}
          </div>
          <CloseButton aria-label="关闭" onClick={onClose} />
        </div>

        <div className="relative flex min-h-0 flex-1 flex-col">
          <div
            onScroll={scrollFade.onScroll}
            className="flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto overscroll-contain p-5"
          >
            {/* Pending Local Bridge Actions */}
            <section className="flex flex-col gap-2.5">
              <div className="flex items-center gap-2">
                <RiPlugLine className="size-4 text-foreground-icon-tertiary" aria-hidden />
                <span className="text-caption-1-semibold text-text-tertiary">
                  待确认请求 · {localBridgePendingActions.length}
                </span>
              </div>

              {localBridgePendingActions.length === 0 ? (
                <div className="rounded-2xl border border-border-button-default bg-background-secondary-default p-3.5 text-body-2-regular text-text-tertiary">
                  没有等待确认的外部请求。
                </div>
              ) : (
                <div className="flex flex-col gap-2.5">
                  {localBridgePendingActions.map((action) => (
                    <div
                      key={action.request_id}
                      className="flex flex-col gap-2.5 rounded-2xl border border-accent-500/40 bg-background-secondary-default p-3.5"
                    >
                      <div className="min-w-0">
                        <div className="text-body-medium text-text-primary">
                          {action.client_display_name} ·{" "}
                          {action.action_kind === "bundle.send"
                            ? "发送资料包"
                            : action.action_kind === "bundle.import"
                              ? "导入资料包"
                              : "撤回导入"}
                        </div>
                        <div className="mt-0.5 text-caption-1-medium text-text-tertiary">
                          {action.bundle_type ? `类型 ${action.bundle_type} · ` : ""}
                          <span dir="ltr" className="font-mono">
                            {action.client_id}
                          </span>
                        </div>
                      </div>
                      <div className="flex items-center justify-end gap-2">
                        <Button
                          variant="secondary"
                          size="xs"
                          disabled={busy === "open"}
                          onClick={() => void respondLocalBridgePendingAction(action, false)}
                        >
                          拒绝
                        </Button>
                        <Button
                          variant="primary"
                          size="xs"
                          disabled={busy === "open"}
                          onClick={() => void respondLocalBridgePendingAction(action, true)}
                        >
                          允许
                        </Button>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </section>

            {/* Staged Bundles */}
            <section className="flex flex-col gap-2.5">
              <div className="flex items-center gap-2">
                <RiFolderZipLine className="size-4 text-foreground-icon-tertiary" aria-hidden />
                <span className="text-caption-1-semibold text-text-tertiary">
                  收到的资料包 · {pendingBundles.length}
                </span>
              </div>

              {pendingBundles.length === 0 ? (
                <div className="rounded-2xl border border-border-button-default bg-background-secondary-default p-3.5 text-body-2-regular text-text-tertiary">
                  没有待处理的资料包。
                </div>
              ) : (
                <div className="flex flex-col gap-2.5">
                  {pendingBundles.map((bundle) => (
                    <div
                      key={bundle.bundle_id}
                      className="flex flex-col gap-2.5 rounded-2xl border border-border-button-default bg-background-secondary-default p-3.5"
                    >
                      <div className="min-w-0">
                        <div className="text-body-medium text-text-primary">
                          {bundle.display_name}
                        </div>
                        <div className="mt-0.5 text-caption-1-medium text-text-tertiary">
                          {bundle.bundle_type} · {bundle.file_count} 个文件 ·{" "}
                          {formatBytes(bundle.total_bytes)} · 来自 {bundle.source_app || "未知应用"}{" "}
                          · {bundleStatusLabel(bundle)}
                        </div>
                      </div>
                      <div className="flex items-center justify-end gap-2">
                        {bundle.can_import_now ? (
                          <Button
                            variant="primary"
                            size="xs"
                            disabled={busy === "bundle-import"}
                            onClick={() => void importCurrentStagedBundle(bundle, "reject")}
                          >
                            导入
                          </Button>
                        ) : (
                          <Chip variant="caption" color="neutral">
                            {bundle.import_blocking_reason === "not_importable"
                              ? "仅暂存"
                              : "不可导入"}
                          </Chip>
                        )}
                        <Button
                          variant="danger"
                          size="xs"
                          disabled={busy === "open"}
                          onClick={() => void deleteCurrentStagedBundle(bundle)}
                        >
                          删除
                        </Button>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </section>

            {/* Processed Bundles */}
            {historyBundles.length > 0 && (
              <section className="flex flex-col gap-2.5">
                <span className="text-caption-1-semibold text-text-tertiary">已处理</span>
                <div className="flex flex-col divide-y divide-separator-border overflow-hidden rounded-2xl border border-border-button-default bg-background-secondary-default">
                  {historyBundles.map((bundle) => (
                    <div
                      key={bundle.bundle_id}
                      className="flex items-center justify-between gap-3 px-3.5 py-2.5"
                    >
                      <div className="min-w-0">
                        <div className="truncate text-body-2-medium text-text-primary">
                          {bundle.display_name}
                        </div>
                        <div className="truncate text-caption-1-medium text-text-tertiary">
                          {bundleStatusLabel(bundle)}
                        </div>
                      </div>
                      {bundle.staging_status === "imported" && (
                        <Button
                          variant="secondary"
                          size="xs"
                          disabled={busy === "bundle-import"}
                          onClick={() => void rollbackCurrentBundle(bundle)}
                        >
                          撤回导入
                        </Button>
                      )}
                    </div>
                  ))}
                </div>
              </section>
            )}
          </div>
          <ScrollFade progress={scrollFade.progress} />
        </div>
      </aside>
    </div>
  );
}
