use chrono::{Datelike, Days, NaiveDate};

/// 当前时间戳（ISO 8601 UTC，带毫秒 + Z），与 TS 版序列化格式一致
pub fn now_iso() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

/// 今天（本地时区日期）
pub fn today() -> NaiveDate {
    chrono::Local::now().date_naive()
}

/// 本周开始：周一
pub fn start_of_week(d: NaiveDate) -> NaiveDate {
    let dow = d.weekday().num_days_from_monday(); // 周一=0
    d.checked_sub_days(Days::new(dow as u64)).unwrap_or(d)
}

/// 本周结束：下周一（开区间）
pub fn end_of_week(d: NaiveDate) -> NaiveDate {
    start_of_week(d)
        .checked_add_days(Days::new(7))
        .unwrap_or(d)
}

/// 解析 YYYY-MM-DD；失败回退到今天
pub fn parse_date(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(&s[..s.len().min(10)], "%Y-%m-%d").unwrap_or_else(|_| today())
}

/// target 距 today 的整天数（负数为已过期）
pub fn days_until(target: NaiveDate, now: NaiveDate) -> i64 {
    (target - now).num_days()
}
