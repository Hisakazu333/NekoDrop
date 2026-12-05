import React, { useEffect, useRef, useState } from "react";
import { RiPlayLine, RiStopLine } from "@remixicon/react";
import { Button } from "@/ui/controls";
import { Input } from "@/ui/controls";
import { invokeCommand } from "../tauri";
import { useAppContext } from "../context/AppContext";

interface TerminalSession {
  session_id: string;
  cwd: string;
  shell_label: string;
}

interface TerminalPoll {
  chunks: Array<{ stream: "stdout" | "stderr"; bytes: number[] }>;
  exited: boolean;
  exit_code: number | null;
  dropped_bytes: number;
}

interface RemoteTerminalPanelProps {
  deviceId: string;
  cwd: string;
  onError: (message: string | null) => void;
}

export function RemoteTerminalPanel({ deviceId, cwd, onError }: RemoteTerminalPanelProps) {
  const { t } = useAppContext();
  const [session, setSession] = useState<TerminalSession | null>(null);
  const [input, setInput] = useState("");
  const [output, setOutput] = useState("");
  const [starting, setStarting] = useState(false);
  const [sending, setSending] = useState(false);
  const outputRef = useRef<HTMLPreElement>(null);
  const decodersRef = useRef(new Map<"stdout" | "stderr", TextDecoder>());
  const lastStreamRef = useRef<"stdout" | "stderr" | null>(null);
  const droppedBytesRef = useRef(0);

  useEffect(() => {
    const element = outputRef.current;
    if (element) element.scrollTop = element.scrollHeight;
  }, [output]);

  useEffect(() => {
    if (!session) return;
    let active = true;
    let timer: number | undefined;
    const poll = async () => {
      try {
        const result = await invokeCommand<TerminalPoll>("remote_access_poll_terminal", {
          deviceId,
          sessionId: session.session_id
        });
        if (!active) return;
        if (result.chunks.length) {
          let decoded = "";
          for (const chunk of result.chunks) {
            let decoder = decodersRef.current.get(chunk.stream);
            if (!decoder) {
              decoder = new TextDecoder("utf-8");
              decodersRef.current.set(chunk.stream, decoder);
            }
            const text = decoder.decode(Uint8Array.from(chunk.bytes), { stream: true });
            if (!text) continue;
            if (lastStreamRef.current !== chunk.stream) {
              decoded += `${decoded ? "\n" : ""}[${chunk.stream}]\n`;
              lastStreamRef.current = chunk.stream;
            }
            decoded += text;
          }
          if (decoded) setOutput((current) => `${current}${decoded}`.slice(-60000));
        }
        if (result.dropped_bytes > droppedBytesRef.current) {
          const dropped = result.dropped_bytes - droppedBytesRef.current;
          setOutput((current) => `${current}\n[终端输出丢弃 ${dropped} 字节]\n`);
          droppedBytesRef.current = result.dropped_bytes;
        }
        if (result.exited) {
          let remainder = "";
          for (const decoder of decodersRef.current.values()) remainder += decoder.decode();
          decodersRef.current.clear();
          setOutput((current) => `${current}${remainder}\n[进程退出，状态码 ${result.exit_code ?? "未知"}]\n`);
          setSession(null);
          return;
        }
      } catch (cause) {
        if (active) onError(cause instanceof Error ? cause.message : String(cause));
      }
      if (active) timer = window.setTimeout(() => void poll(), 400);
    };
    void poll();
    return () => {
      active = false;
      if (timer !== undefined) window.clearTimeout(timer);
    };
  }, [deviceId, onError, session?.session_id]);

  useEffect(() => {
    if (!session) return;
    const sessionId = session.session_id;
    return () => {
      void invokeCommand("remote_access_close_terminal", { deviceId, sessionId }).catch(() => undefined);
    };
  }, [deviceId, session?.session_id]);

  const startTerminal = async () => {
    setStarting(true);
    onError(null);
    setOutput("");
    decodersRef.current.clear();
    lastStreamRef.current = null;
    droppedBytesRef.current = 0;
    try {
      const next = await invokeCommand<TerminalSession>("remote_access_start_terminal", {
        deviceId,
        cwd
      });
      setSession(next);
    } catch (cause) {
      onError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setStarting(false);
    }
  };

  const sendInput = async (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (!session || !input.trim()) return;
    const command = input;
    setInput("");
    setSending(true);
    onError(null);
    try {
      await invokeCommand("remote_access_terminal_input", {
        deviceId,
        sessionId: session.session_id,
        input: `${command}\n`
      });
    } catch (cause) {
      onError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setSending(false);
    }
  };

  const closeTerminal = () => setSession(null);

  return (
    <div className="flex min-h-0 flex-1 flex-col p-4">
      <div className="flex flex-wrap items-center justify-between gap-3 border-b border-separator-border pb-3">
        <div className="min-w-0">
          <div className="text-body-2-medium text-text-primary">
            {session ? `${session.shell_label} · ${session.cwd}` : `Shell · ${cwd}`}
          </div>
          <div className="text-caption-1-medium text-text-tertiary">
            {t(session ? "已连接到目标设备" : "在目标设备上启动系统 shell")}
          </div>
        </div>
        {session ? (
          <Button variant="secondary" size="small" leadingIcon={RiStopLine} onClick={closeTerminal}>
            {t("关闭终端")}
          </Button>
        ) : (
          <Button
            variant="primary"
            size="small"
            leadingIcon={RiPlayLine}
            disabled={starting}
            onClick={() => void startTerminal()}
          >
            {t(starting ? "正在启动" : "启动终端")}
          </Button>
        )}
      </div>
      <pre
        ref={outputRef}
        aria-live="polite"
        className="my-3 min-h-0 flex-1 overflow-auto rounded-xl border border-border-button-default bg-background-secondary-default p-4 font-mono text-caption-1-medium leading-5 text-text-primary whitespace-pre-wrap break-words"
      >
        {output || t(session ? "等待 shell 输出…" : "终端输出会显示在这里")}
      </pre>
      <form className="flex items-end gap-2" onSubmit={(event) => void sendInput(event)}>
        <Input
          aria-label={t("运行")}
          size="small"
          value={input}
          onChange={setInput}
          placeholder={t(session ? "输入命令并按 Enter" : "启动终端后输入命令")}
          disabled={!session || sending}
          className="min-w-0 flex-1"
          dir="auto"
        />
        <Button
          type="submit"
          variant="primary"
          size="small"
          leadingIcon={RiPlayLine}
          disabled={!session || sending || !input.trim()}
        >
          {t("运行")}
        </Button>
      </form>
    </div>
  );
}
