//! Send rate limiting applied at the progress callback layer.

use super::*;

/* ------------------------------------------------------------------ */
/* 发送限速 / send throttle                                            */
/* ------------------------------------------------------------------ */

/// 单次最长睡眠：保证取消标志在 100ms 内仍被协议层轮询到。
pub const SEND_PACER_MAX_SLEEP_NS: u128 = 100 * 1_000_000;

/// 纯计算：本窗口已发 bytes、已耗 elapsed_ns 时，为守住 limit_bps 还需睡多久。
/// None 表示无需睡眠（不限速或尚未超速）。
pub fn throttle_sleep_ns(limit_bps: u64, window_bytes: u64, elapsed_ns: u128) -> Option<u128> {
    if limit_bps == 0 || window_bytes == 0 {
        return None;
    }
    // 允许发掉的字节 = 速率 × 已耗时间；超出部分折算成需要等待的时间
    let allowed_ns = (window_bytes as u128)
        .saturating_mul(1_000_000_000)
        .saturating_div(limit_bps as u128);
    if allowed_ns <= elapsed_ns {
        return None;
    }
    Some((allowed_ns - elapsed_ns).min(SEND_PACER_MAX_SLEEP_NS))
}

/// 进度回调层限速器：在发送线程的块间隙就地睡眠，无需改动协议签名。
pub struct SendPacer {
    limit_bps: u64,
    window_start: Instant,
    window_anchor: u64,
    window_bytes: u64,
}

impl SendPacer {
    /// limit_kbps = 0 表示不限速。
    pub fn from_kbps(limit_kbps: u32) -> Self {
        Self {
            limit_bps: u64::from(limit_kbps) * 1024,
            window_start: Instant::now(),
            window_anchor: 0,
            window_bytes: 0,
        }
    }

    pub fn is_unlimited(&self) -> bool {
        self.limit_bps == 0
    }

    /// 观测累计进度并在超速时睡眠。窗口重置保证长传输不会累计历史等待。
    pub fn observe(&mut self, cumulative_bytes: u64) {
        if self.is_unlimited() {
            return;
        }
        self.window_bytes = cumulative_bytes.saturating_sub(self.window_anchor);
        let elapsed = self.window_start.elapsed().as_nanos();
        if let Some(sleep_ns) = throttle_sleep_ns(self.limit_bps, self.window_bytes, elapsed) {
            std::thread::sleep(Duration::from_nanos(sleep_ns as u64));
        }
        // 窗口超过 1 秒则重新锚定，避免长时间运行后浮点式漂移
        if self.window_start.elapsed() >= Duration::from_secs(1) {
            self.window_anchor = cumulative_bytes;
            self.window_start = Instant::now();
        }
    }
}
