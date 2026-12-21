//! 使用统计：transcript 解析去重、本地时间分桶、范围与日均聚合
use crate::stats::{bucket_turns, build_stats, parse_lines, range_stats, RangeStats};
use chrono::NaiveDate;

const UTC8: fn(i64) -> i32 = |_| 8 * 3600;

fn date(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}

fn buckets(pairs: &[(usize, u64)]) -> [u64; 24] {
    let mut b = [0u64; 24];
    for (h, v) in pairs {
        b[*h] = *v;
    }
    b
}

/// 流式快照（同 message.id 多行）只计一次且取最大；user 行不计；Token 为四项之和
#[test]
fn stats_parse_dedups_streaming_snapshots() {
    let lines = vec![
        r#"{"type":"user","timestamp":"2026-01-05T00:00:00.000Z","cwd":"D:\\proj","message":{"role":"user","content":"hi"}}"#.to_string(),
        // 第一帧：10+5+100+0=115
        r#"{"type":"assistant","timestamp":"2026-01-05T03:00:00.000Z","message":{"id":"msg_a","usage":{"input_tokens":10,"output_tokens":5,"cache_read_input_tokens":100,"cache_creation_input_tokens":0}}}"#.to_string(),
        // 末帧：10+20+100+0=130
        r#"{"type":"assistant","timestamp":"2026-01-05T03:00:09.000Z","message":{"id":"msg_a","usage":{"input_tokens":10,"output_tokens":20,"cache_read_input_tokens":100,"cache_creation_input_tokens":0}}}"#.to_string(),
        // 另一条：1+2+3+4=10
        r#"{"type":"assistant","timestamp":"2026-01-04T17:30:00.000Z","message":{"id":"msg_b","usage":{"input_tokens":1,"output_tokens":2,"cache_read_input_tokens":3,"cache_creation_input_tokens":4}}}"#.to_string(),
    ];
    let (turns, cwd) = parse_lines(lines.into_iter(), UTC8);
    assert_eq!(cwd.as_deref(), Some("D:\\proj"));
    let mut totals: Vec<u64> = turns.iter().map(|t| t.total).collect();
    totals.sort();
    assert_eq!(totals, vec![10, 130]);

    // msg_a：UTC 03:00 → 本地 11 点；msg_b：UTC 17:30（1/4）→ 本地 1/5 01:30
    let days = bucket_turns(&turns);
    assert_eq!(days.len(), 1);
    assert_eq!(days["2026-01-05"], buckets(&[(1, 10), (11, 130)]));
}

/// 没有 message.id 的行退回行 uuid：uuid 不同就各算各的
#[test]
fn stats_parse_falls_back_to_uuid() {
    let line = |uuid: &str, n: u64| {
        format!(
            r#"{{"type":"assistant","uuid":"{uuid}","timestamp":"2026-01-05T03:00:00.000Z","message":{{"usage":{{"output_tokens":{n}}}}}}}"#
        )
    };
    let (turns, _) = parse_lines(vec![line("u1", 7), line("u2", 9)].into_iter(), UTC8);
    let sum: u64 = turns.iter().map(|t| t.total).sum();
    assert_eq!(sum, 16);
}

/// 日均按日历天数算（没使用的日子也算），范围含今天；「全部」从首个有用量之日算起
#[test]
fn stats_range_divides_by_calendar_days() {
    let days = day_map(&[
        ("2026-11-20", buckets(&[(3, 60)])),
        ("2026-12-10", buckets(&[(3, 70)])),
        ("2026-12-12", buckets(&[(3, 35)])),
    ]);
    let today = date("2026-12-12");
    let r = |start: NaiveDate| range_stats(&days, start, today);
    let s = |total: u64, avg: u64, d| RangeStats { total, daily_avg: avg, days: d };
    assert_eq!(r(today), s(35, 35, 1));
    assert_eq!(r(date("2026-12-06")), s(105, 15, 7));
    // 165/30 = 5.5 → 5
    assert_eq!(r(date("2026-11-13")), s(165, 5, 30));
    // 全部：11-20 到 12-12 共 23 天，165/23 = 7.17 → 7
    assert_eq!(r(date("2026-11-20")), s(165, 7, 23));
}

/// 小时按有用量的天数平均；星期几按该星期几里有用量的天数平均；项目按尺度筛选、降序、0 的不列
#[test]
fn stats_build_averages_and_project_order() {
    let days = day_map(&[
        ("2026-01-05", buckets(&[(11, 130)])), // 周一
        ("2026-01-12", buckets(&[(1, 60)])),   // 周一
        ("2026-01-13", buckets(&[(1, 10)])),   // 周二
    ]);
    let project_days = [
        ("a", day_map(&[("2026-01-05", buckets(&[(11, 130)])), ("2026-12-10", buckets(&[(3, 70)]))])),
        ("b", day_map(&[("2026-01-12", buckets(&[(1, 60)]))])),
        ("z", day_map(&[])),
    ]
    .into_iter()
    .map(|(p, d)| (p.to_string(), d))
    .collect();
    let s = build_stats(&days, &project_days, date("2026-12-12"), false);

    assert_eq!(s.hours[11], 43); // 130/3
    assert_eq!(s.hours[1], 23); // (60+10)/3
    assert_eq!(s.hours[0], 0);
    assert_eq!(s.weekdays, vec![95, 10, 0, 0, 0, 0, 0]); // 周一 (130+60)/2，周二 10/1

    let list = |ps: &[crate::stats::ProjectStat]| -> Vec<(String, u64)> {
        ps.iter().map(|p| (p.path.clone(), p.total)).collect()
    };
    assert_eq!(list(&s.projects_all), vec![("a".to_string(), 200), ("b".to_string(), 60)]);
    assert_eq!(list(&s.projects_month), vec![("a".to_string(), 70)]);
    // 近 7 天从 12-06 起：只含 a 的 12-10
    assert_eq!(list(&s.projects_week), vec![("a".to_string(), 70)]);
    assert!(s.projects_today.is_empty());
    assert_eq!(s.all, RangeStats { total: 200, daily_avg: 0, days: 342 });
    assert!(!s.scanning);
}

fn day_map(entries: &[(&str, [u64; 24])]) -> crate::stats::DayBuckets {
    entries.iter().map(|(d, b)| (d.to_string(), *b)).collect()
}

/// 小时/星期几图按时长过滤：只聚合范围内的日期，分母是范围内有记录的天数
#[test]
fn stats_build_filters_hourly_weekday_by_range() {
    use std::collections::BTreeMap;
    let days = day_map(&[
        ("2026-12-01", buckets(&[(5, 20)])),  // 周二，近 30 天内、近 7 天外
        ("2026-12-10", buckets(&[(3, 70)])),  // 周四，近 7 天内
    ]);
    let s = build_stats(&days, &BTreeMap::new(), date("2026-12-12"), false);

    // 今日（12-12）无数据：全 0
    assert!(s.hours_today.iter().all(|&v| v == 0));
    assert!(s.weekdays_today.iter().all(|&v| v == 0));
    // 近 7 天（12-06 起）：只有 12-10，分母 1 天
    assert_eq!(s.hours_week[3], 70);
    assert_eq!(s.hours_week[5], 0);
    assert_eq!(s.weekdays_week, vec![0, 0, 0, 70, 0, 0, 0]); // 周四 70
    // 近 30 天（11-13 起）：两天都有，分母 2 天
    assert_eq!(s.hours_month[3], 35); // 70/2
    assert_eq!(s.hours_month[5], 10); // 20/2
    assert_eq!(s.weekdays_month, vec![0, 20, 0, 70, 0, 0, 0]); // 周二 20，周四 70
    // 全部：两天 ÷ 2
    assert_eq!(s.hours[3], 35);
    assert_eq!(s.hours[5], 10);
    assert_eq!(s.weekdays[1], 20);
    assert_eq!(s.all.total, 90);
}
