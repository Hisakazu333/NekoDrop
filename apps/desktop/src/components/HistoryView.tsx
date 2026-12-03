import React, { useState } from "react";
import {
  RiArrowUpLine,
  RiDownload2Line,
  RiFileCopyLine,
  RiCheckLine,
  RiFolderOpenLine,
  RiRefreshLine,
  RiDeleteBinLine,
  RiSearchLine
} from "@remixicon/react";
import { Button } from "@/components/base/buttons/button";
import { IconButton } from "@/components/base/buttons/icon-button";
import { Chip, type ChipColor } from "@/components/base/badges/chip";
import { Input } from "@/components/base/input/input";
import {
  SegmentedControl,
  SegmentedControlItem
} from "@/components/base/segmented-control/segmented-control";
import {
  Table,
  TableHeader,
  TableColumn,
  TableBody,
  TableRow,
  TableCell
} from "@/components/base/table/table";
import { ScrollFade, useScrollFade } from "@/components/foundations/scroll-fade/scroll-fade";
import { useAppContext } from "../context/AppContext";
import { formatBytes } from "../transferProgress";
import { copyTextToClipboard } from "../context/helpers";
import { invokeCommand } from "../tauri";
import type { TransferDto } from "../types";

function statusMeta(transfer: TransferDto): { text: string; color: ChipColor } {
  const status = transfer.status;
  if (status === "succeeded" || status === "done" || status === "completed") {
    return { text: "成功", color: "lime" };
  }
  if (status === "failed") return { text: "失败", color: "rose" };
  if (status === "cancelled") return { text: "已取消", color: "neutral" };
  if (status === "transferring" || status === "awaiting_approval") {
    return { text: "进行中", color: "blue" };
  }
  return { text: status, color: "neutral" };
}

function formatTime(ms: number | null | undefined) {
  if (!ms) return "—";
  const date = new Date(Number(ms));
  return `${date.getMonth() + 1}/${date.getDate()} ${String(date.getHours()).padStart(2, "0")}:${String(date.getMinutes()).padStart(2, "0")}`;
}

/**
 * 传输历史页（BoardUI 统计卡片 + SegmentedControl + Input 搜索 + React Aria Table）。
 */
export function HistoryView() {
  const {
    transfers,
    resendTransfer,
    openTransferLocation,
    deleteTransfer,
    clearTransferHistory,
    setToast,
    setError,
    busy
  } = useAppContext();
  const [filter, setFilter] = useState<"all" | "send" | "receive">("all");
  const [query, setQuery] = useState("");
  const [copyingId, setCopyingId] = useState<string | null>(null);
  const scrollFade = useScrollFade();

  const isTextSnippet = (transfer: TransferDto) =>
    transfer.direction === "receive" &&
    (transfer.status === "succeeded" || transfer.status === "done" || transfer.status === "completed") &&
    transfer.file_count === 1 &&
    (transfer.root_name ?? "").toLowerCase().endsWith(".txt");

  const copyReceivedText = async (transfer: TransferDto) => {
    setCopyingId(transfer.id);
    try {
      const text = await invokeCommand<string>("read_received_text", { transferId: transfer.id });
      await copyTextToClipboard(text);
      setToast?.("文本已复制到剪贴板");
    } catch (error) {
      setError?.(error instanceof Error ? error.message : String(error));
    } finally {
      setCopyingId(null);
    }
  };

  const succeeded = transfers.filter(
    (transfer) =>
      transfer.status === "succeeded" || transfer.status === "done" || transfer.status === "completed"
  );
  const failed = transfers.filter((transfer) => transfer.status === "failed");
  const totalBytes = succeeded.reduce((sum, transfer) => sum + transfer.total_bytes, 0);

  const visible = transfers.filter((transfer) => {
    if (filter !== "all" && transfer.direction !== filter) return false;
    const q = query.trim().toLowerCase();
    if (!q) return true;
    return (
      (transfer.root_name ?? "").toLowerCase().includes(q) ||
      (transfer.peer_name ?? "").toLowerCase().includes(q) ||
      statusMeta(transfer).text.toLowerCase().includes(q)
    );
  });

  return (
    <div className="relative flex min-h-0 flex-1 flex-col">
      <div
        onScroll={scrollFade.onScroll}
        className="flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto overscroll-contain px-6 py-5"
      >
        <div className="flex flex-col gap-1">
          <h2 className="text-title-2-medium text-text-primary">历史</h2>
          <p className="text-body-2-regular text-text-secondary">最近的发送与接收记录</p>
        </div>

        {/* Summary Stat Cards */}
        <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
          <div className="flex flex-col gap-1 rounded-2xl border border-border-button-default bg-background-secondary-default p-3.5">
            <span className="text-caption-1-medium text-text-tertiary">总记录</span>
            <span className="text-title-2-medium text-text-primary tabular-nums">
              {transfers.length}
            </span>
          </div>
          <div className="flex flex-col gap-1 rounded-2xl border border-border-button-default bg-background-secondary-default p-3.5">
            <span className="text-caption-1-medium text-text-tertiary">成功</span>
            <span className="text-title-2-medium text-status-lime-text tabular-nums">
              {succeeded.length}
            </span>
          </div>
          <div className="flex flex-col gap-1 rounded-2xl border border-border-button-default bg-background-secondary-default p-3.5">
            <span className="text-caption-1-medium text-text-tertiary">失败</span>
            <span
              className={`text-title-2-medium tabular-nums ${
                failed.length > 0 ? "text-text-error-primary" : "text-text-primary"
              }`}
            >
              {failed.length}
            </span>
          </div>
          <div className="flex flex-col gap-1 rounded-2xl border border-border-button-default bg-background-secondary-default p-3.5">
            <span className="text-caption-1-medium text-text-tertiary">累计传输</span>
            <span className="text-title-2-medium text-text-primary tabular-nums">
              {formatBytes(totalBytes)}
            </span>
          </div>
        </div>

        {/* Filter & Search toolbar */}
        <div className="flex flex-wrap items-center gap-3">
          <SegmentedControl
            aria-label="按方向筛选"
            selectedKeys={[filter]}
            onSelectionChange={(keys) => {
              const first = Array.from(keys)[0];
              if (first === "all" || first === "send" || first === "receive") setFilter(first);
            }}
          >
            <SegmentedControlItem id="all">全部</SegmentedControlItem>
            <SegmentedControlItem id="send">发送</SegmentedControlItem>
            <SegmentedControlItem id="receive">接收</SegmentedControlItem>
          </SegmentedControl>

          {transfers.length > 3 && (
            <Input
              aria-label="搜索历史记录"
              size="small"
              type="search"
              leadingIcon={RiSearchLine}
              placeholder="搜索名称 / 对方 / 状态…"
              value={query}
              onChange={setQuery}
              className="max-w-[240px] flex-1"
            />
          )}

          {transfers.length > 0 && (
            <Button
              variant="danger"
              size="small"
              leadingIcon={RiDeleteBinLine}
              onClick={() => void clearTransferHistory()}
              className="ms-auto"
            >
              清空历史
            </Button>
          )}
        </div>

        {/* BoardUI Table */}
        <div className="overflow-hidden rounded-2xl border border-border-button-default bg-background-secondary-default">
          {visible.length === 0 ? (
            <div className="p-6 text-center text-body-2-regular text-text-tertiary">
              {query.trim() ? `没有匹配「${query.trim()}」的记录。` : "还没有传输记录。"}
            </div>
          ) : (
            <Table aria-label="传输历史记录" size="sm">
              <TableHeader>
                <TableColumn isRowHeader>名称</TableColumn>
                <TableColumn>对方</TableColumn>
                <TableColumn>大小</TableColumn>
                <TableColumn>状态</TableColumn>
                <TableColumn>时间</TableColumn>
                <TableColumn>操作</TableColumn>
              </TableHeader>
              <TableBody items={visible}>
                {(transfer) => {
                  const meta = statusMeta(transfer);
                  return (
                    <TableRow id={transfer.id} key={transfer.id}>
                      <TableCell>
                        <div className="flex min-w-0 items-center gap-2">
                          <span className="inline-flex size-6 shrink-0 items-center justify-center rounded-md bg-background-tertiary-default text-foreground-icon-secondary">
                            {transfer.direction === "send" ? (
                              <RiArrowUpLine className="size-3.5" aria-hidden />
                            ) : (
                              <RiDownload2Line className="size-3.5" aria-hidden />
                            )}
                          </span>
                          <div className="min-w-0">
                            <div className="max-w-[200px] truncate text-body-2-medium text-text-primary">
                              {transfer.root_name || "未命名传输"}
                            </div>
                            {transfer.error_message && (
                              <div className="max-w-[200px] truncate text-caption-1-medium text-text-error-primary">
                                {transfer.error_message}
                              </div>
                            )}
                          </div>
                        </div>
                      </TableCell>
                      <TableCell>
                        <span className="text-body-2-regular text-text-secondary">
                          {transfer.peer_name ?? "—"}
                        </span>
                      </TableCell>
                      <TableCell>
                        <span className="text-body-2-regular text-text-secondary tabular-nums">
                          {transfer.file_count} 项 · {formatBytes(transfer.total_bytes)}
                        </span>
                      </TableCell>
                      <TableCell>
                        <Chip variant="caption" color={meta.color}>
                          {meta.text}
                        </Chip>
                      </TableCell>
                      <TableCell>
                        <span className="text-caption-1-medium text-text-tertiary tabular-nums">
                          {formatTime(transfer.updated_at_ms ?? null)}
                        </span>
                      </TableCell>
                      <TableCell>
                        <div className="flex items-center gap-1">
                          {isTextSnippet(transfer) && (
                            <IconButton
                              aria-label="复制文本到剪贴板"
                              icon={copyingId === transfer.id ? RiCheckLine : RiFileCopyLine}
                              size="small"
                              disabled={busy === "open" || copyingId === transfer.id}
                              onClick={() => void copyReceivedText(transfer)}
                              title="复制文本到剪贴板"
                            />
                          )}
                          <IconButton
                            aria-label="打开位置"
                            icon={RiFolderOpenLine}
                            size="small"
                            onClick={() => void openTransferLocation(transfer)}
                            title="打开位置"
                          />
                          <IconButton
                            aria-label="重新发送"
                            icon={RiRefreshLine}
                            size="small"
                            onClick={() => void resendTransfer(transfer)}
                            title="重新发送"
                          />
                          <IconButton
                            aria-label="删除记录"
                            icon={RiDeleteBinLine}
                            size="small"
                            onClick={() => void deleteTransfer(transfer)}
                            title="删除记录"
                          />
                        </div>
                      </TableCell>
                    </TableRow>
                  );
                }}
              </TableBody>
            </Table>
          )}
        </div>
      </div>
      <ScrollFade progress={scrollFade.progress} />
    </div>
  );
}
