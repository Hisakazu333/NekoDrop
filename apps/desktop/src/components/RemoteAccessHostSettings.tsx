import React, { useEffect, useState } from "react";
import {
  RiDeleteBinLine, RiErrorWarningLine, RiFolder3Line, RiShieldCheckLine, RiTerminalBoxLine
} from "@remixicon/react";
import { Button, Chip, Switch } from "@/ui/controls";
import { useAppContext } from "../context/AppContext";
import { errorMessage } from "../context/helpers";
import { invokeCommand } from "../tauri";

/** 本机作为被控端的远程工作区状态，对应 Rust `RemoteAccessHostStatus`。 */
interface RemoteAccessHostStatus {
  enabled: boolean;
  listening: boolean;
  port: number;
  shared_root: string | null;
  shared_root_label: string | null;
  terminal_enabled: boolean;
  active_terminals: number;
  error: string | null;
}

type HostCommand =
  | "set_remote_access_enabled"
  | "select_remote_access_shared_root"
  | "clear_remote_access_shared_root"
  | "set_remote_access_terminal_enabled";

/**
 * 设置页「远程工作区 · 允许被控制」。默认全部关闭（#296）：
 * 配对不授予远程访问；共享文件夹只能在本机选择；远程终端需单独确认开启。
 */
export function RemoteAccessHostSettings() {
  const { setToast, setError, t } = useAppContext();
  const [status, setStatus] = useState<RemoteAccessHostStatus | null>(null);
  const [pending, setPending] = useState(false);

  useEffect(() => {
    let active = true;
    void invokeCommand<RemoteAccessHostStatus>("get_remote_access_host_status")
      .then((next) => { if (active) setStatus(next); })
      .catch((cause) => { if (active) setError?.(errorMessage(cause)); });
    return () => { active = false; };
  }, []);

  async function run(command: HostCommand, args: Record<string, unknown> | undefined, toast: string) {
    setPending(true);
    setError?.(null);
    try {
      const next = await invokeCommand<RemoteAccessHostStatus>(command, args);
      setStatus(next);
      setToast?.(t(toast));
    } catch (cause) {
      setError?.(errorMessage(cause));
    } finally {
      setPending(false);
    }
  }

  const enabled = status?.enabled ?? false;
  const listeningChip = !enabled
    ? <Chip variant="caption" color="neutral">{t("已关闭")}</Chip>
    : status?.listening
      ? <Chip variant="caption" color="lime">{t("监听中 · 端口 {port}", { port: status.port })}</Chip>
      : <Chip variant="caption" color="orange">{t("未能监听")}</Chip>;

  return (
    <section className="flex flex-col gap-2.5" aria-labelledby="remote-access-host-title">
      <div className="flex items-center gap-2">
        <RiShieldCheckLine className="size-4 text-foreground-icon-primary" aria-hidden />
        <h3 id="remote-access-host-title" className="text-body-medium text-text-primary">{t("远程工作区 · 允许被控制")}</h3>
      </div>
      <div className="flex flex-col divide-y divide-separator-border rounded-2xl border border-border-button-default bg-background-secondary-default">
        <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
          <div className="min-w-0 max-w-[420px]">
            <div className="text-body-2-medium text-text-primary">{t("允许远程工作区")}</div>
            <div className="text-caption-1-medium text-text-tertiary">
              {t("开启后，已配对设备可以访问下面选择的共享文件夹；配对本身不会授予远程访问。")}
            </div>
          </div>
          <div className="flex items-center gap-2">
            {listeningChip}
            <Switch aria-label={t("允许远程工作区")} size="sm" isSelected={enabled} isDisabled={!status || pending}
              onChange={(checked) => void run("set_remote_access_enabled", { enabled: checked },
                checked ? "远程工作区已开启" : "远程工作区已关闭")} />
          </div>
        </div>

        <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
          <div className="min-w-0">
            <div className="text-body-2-medium text-text-primary">{t("共享文件夹")}</div>
            <div className="max-w-[320px] truncate text-caption-1-medium text-text-tertiary" title={status?.shared_root ?? undefined}>
              {status?.shared_root ?? t("未选择：远程设备无法访问任何文件")}
            </div>
          </div>
          <div className="flex items-center gap-2">
            <Button variant="secondary" size="xs" leadingIcon={RiFolder3Line} disabled={!status || pending}
              onClick={() => void run("select_remote_access_shared_root", undefined, "共享文件夹已更新")}>
              {t("选择文件夹")}
            </Button>
            {status?.shared_root && (
              <Button variant="secondary" size="xs" leadingIcon={RiDeleteBinLine} disabled={pending}
                onClick={() => void run("clear_remote_access_shared_root", undefined, "已移除共享文件夹")}>
                {t("移除")}
              </Button>
            )}
          </div>
        </div>

        <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
          <div className="min-w-0 max-w-[420px]">
            <div className="flex items-center gap-1.5 text-body-2-medium text-text-primary">
              <RiTerminalBoxLine className="size-4 text-foreground-icon-tertiary" aria-hidden />
              {t("允许远程终端")}
            </div>
            <div className="text-caption-1-medium text-status-rose-text">
              {t("终端以你的账户身份运行命令，可访问这个账户能访问的全部文件，不受共享文件夹限制。只对完全信任的设备开启。")}
            </div>
          </div>
          <div className="flex items-center gap-2">
            {(status?.active_terminals ?? 0) > 0 && (
              <Chip variant="caption" color="orange">{t("{count} 个终端会话", { count: status?.active_terminals ?? 0 })}</Chip>
            )}
            <Switch aria-label={t("允许远程终端")} size="sm" isSelected={status?.terminal_enabled ?? false}
              isDisabled={!enabled || pending}
              onChange={(checked) => {
                if (checked && !window.confirm(t("远程终端等同于完全控制这个账户，确定开启吗？"))) return;
                void run("set_remote_access_terminal_enabled", { enabled: checked },
                  checked ? "已允许远程终端" : "已关闭远程终端");
              }} />
          </div>
        </div>

        {status?.error && (
          <div role="alert" className="flex items-start gap-2 px-4 py-3 text-caption-1-medium text-status-rose-text">
            <RiErrorWarningLine className="mt-0.5 size-4 shrink-0" aria-hidden />
            <span className="min-w-0 break-words">{status.error}</span>
          </div>
        )}
      </div>
    </section>
  );
}
