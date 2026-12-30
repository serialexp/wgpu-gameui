//! Charts, and the cards that hold them.

use super::*;

/// Forge's chart cards' seeded generator (Park–Miller), so the gallery draws
/// the cards' own data.
pub(super) fn seeded(seed: u64) -> impl FnMut() -> f64 {
    let mut state = seed;
    move || {
        state = state * 16_807 % 2_147_483_647;
        state as f64 / 2_147_483_647.0
    }
}

pub(super) const DAY_MS: f64 = 86_400_000.0;

/// A share, as a whole percentage.
pub(super) fn percent(v: f64) -> String {
    format!("{}%", (v * 100.0).round())
}

/// A count of tokens: `1.2M`, `40k`, `900`.
pub(super) fn tokens(v: f64) -> String {
    if v >= 1e6 {
        format!("{:.1}M", v / 1e6).replace(".0M", "M")
    } else if v >= 1e3 {
        format!("{}k", (v / 1e3).round())
    } else {
        format!("{}", v.round())
    }
}

/// A day of Forge's thinking-share bars.
pub(super) struct ThinkDay {
    label: String,
    long_label: String,
    current: bool,
    segments: [f64; 2],
    share: Option<f64>,
}

/// The data of Forge's `linechart.card.html`, drawn from its stream in its
/// order: a month of usage against a limit, a context sawtooth, and three
/// weeks of thinking share. Its days are local midnights; here they are
/// UTC ones.
pub(super) struct UsageCard {
    x: Vec<f64>,
    weekly: Vec<Option<f64>>,
    five: Vec<Option<f64>>,
    projected: Vec<Option<f64>>,
    context: Vec<Option<f64>>,
    think: Vec<ThinkDay>,
}

pub(super) fn usage_card() -> UsageCard {
    // 2026-09-08, a Tuesday.
    let day = |i: usize| 1_788_825_600_000.0 + i as f64 * DAY_MS;
    let mut rnd = seeded(11);
    let n = 30;
    let (mut weekly, mut five, mut week) = (Vec::new(), Vec::new(), 0.0);
    for i in 0..n {
        if i % 7 == 0 {
            week = 0.0;
        }
        week += 0.06 + rnd() * 0.1;
        weekly.push(Some(if i < n - 1 {
            f64::min(week, 1.04)
        } else {
            week
        }));
        let peak = if i == 18 { 0.25 } else { 0.0 };
        five.push((i != 12 && i != 13).then(|| 0.2 + rnd() * 0.7 + peak));
    }
    let last = weekly[n - 1].unwrap_or(0.0);
    let projected = (0..n + 5)
        .map(|i| match i {
            i if i < n - 1 => None,
            i if i == n - 1 => Some(last),
            i => Some(last + (i - n + 1) as f64 * 0.11),
        })
        .collect();
    weekly.extend([None; 5]);
    five.extend([None; 5]);
    let x = (0..n + 5)
        .map(|i| day(i) + if i == n - 1 { 0.55 * DAY_MS } else { 0.0 })
        .collect();

    let mut context = Vec::new();
    let mut c = 18e3;
    for _ in 0..120 {
        c += 1_500.0 + rnd() * 3_200.0 + if rnd() < 0.06 { 14e3 } else { 0.0 };
        if c > 160e3 {
            c = 26e3 + rnd() * 8e3;
        }
        context.push(Some(c));
    }

    const WEEKDAYS: [&str; 7] = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    let think = (0..21)
        .map(|i| {
            // From Thursday 17 September.
            let (month, date) = if i < 14 {
                ("Sep", 17 + i)
            } else {
                ("Oct", i - 13)
            };
            let weekday = (4 + i) % 7;
            let out = 40e3 + rnd() * 90e3;
            let thinking = if i == 6 {
                0.0
            } else {
                out * (0.3 + rnd() * 1.6)
            };
            let k = if weekday % 6 == 0 { 0.25 } else { 1.0 };
            ThinkDay {
                label: format!("{month} {date}"),
                long_label: format!("{}, {month} {date}", WEEKDAYS[weekday]),
                current: i == 20,
                segments: [out * k, thinking * k],
                share: (i != 6).then(|| thinking / (out + thinking)),
            }
        })
        .collect();
    UsageCard {
        x,
        weekly,
        five,
        projected,
        context,
        think,
    }
}

/// The data of Forge's `linechart-states.card.html`, drawn from its stream
/// in its order: 100,000 noisy points, irregular samples over 2.6 days, 181
/// days, and a dozen bars with an outlier and a share over them.
pub(super) struct StatesCard {
    dense: Vec<Option<f64>>,
    irregular_x: Vec<f64>,
    irregular: Vec<Option<f64>>,
    long_x: Vec<f64>,
    long: Vec<Option<f64>>,
    bars: Vec<[f64; 2]>,
    share: Vec<Option<f64>>,
}

pub(super) fn states_card() -> StatesCard {
    let mut rnd = seeded(5);
    let mut a = 50.0;
    let dense = (0..100_000)
        .map(|_| {
            a += (rnd() - 0.5) * 3.0 + (50.0 - a) * 0.002;
            let spike = if rnd() < 0.0004 { 40.0 } else { 0.0 };
            Some(f64::max(0.0, a + spike))
        })
        .collect();
    // From 2026-10-05 07:00, every 0.3–1.5 hours, now and then 5.
    let start = 1_791_183_600_000.0;
    let (mut irregular_x, mut irregular) = (Vec::new(), Vec::new());
    let mut t = start;
    while t < start + 2.6 * DAY_MS {
        irregular_x.push(t);
        irregular.push(Some(20.0 + rnd() * 60.0));
        t += if rnd() < 0.15 { 5.0 } else { 0.3 + rnd() * 1.2 } * 3_600_000.0;
    }
    // 181 days from 2026-04-09.
    let long_x = (0..181)
        .map(|i| 1_775_692_800_000.0 + f64::from(i) * DAY_MS)
        .collect();
    let mut a = 30.0;
    let long = (0..181)
        .map(|_| {
            a = f64::max(2.0, a + (rnd() - 0.48) * 6.0);
            Some(a)
        })
        .collect();
    let bars = (0..12)
        .map(|i| {
            let t = if i == 4 { 2.2e4 } else { 2e3 + rnd() * 3e3 };
            [t * 0.6, t * 0.4]
        })
        .collect();
    let share = (0..12)
        .map(|i| (i != 8).then(|| 0.2 + rnd() * 0.6))
        .collect();
    StatesCard {
        dense,
        irregular_x,
        irregular,
        long_x,
        long,
        bars,
        share,
    }
}

pub(super) fn chart_sections(
    flow: &mut Flow,
    list: &mut DrawList,
    theme: &Theme,
    input: &InputState,
) {
    let s = StyleResolver::new(theme);
    flow.section(
        list,
        Category::Data,
        "Waffle",
        "share grid, hover fades the rest",
    );
    {
        let categories = [
            WaffleCategory {
                name: "System prompt",
                amount: "3k",
                percent: "1.5%",
                fill: WaffleFill::Solid([0.45, 0.62, 0.8, 1.0]),
                aside: false,
            },
            WaffleCategory {
                name: "Messages",
                amount: "120k",
                percent: "60.0%",
                fill: WaffleFill::Solid([0.55, 0.5, 0.85, 1.0]),
                aside: false,
            },
            WaffleCategory {
                name: "Free space",
                amount: "77k",
                percent: "38.5%",
                fill: WaffleFill::Hatched,
                aside: true,
            },
        ];
        let mut cells = [2u8; 100];
        cells[..2].fill(0);
        cells[2..62].fill(1);
        let waffle = Waffle::new(&categories, &cells, 10);
        let r = flow.cell(list, "10×10 with legend", 340.0, 124.0);
        waffle.draw(r.x, r.y, r.width, list, &s, input);
        let r = flow.cell(list, "Hover fades the rest", 340.0, 124.0);
        waffle
            .hovered(Some(1))
            .draw(r.x, r.y, r.width, list, &s, input);
    }

    flow.section(
        list,
        Category::Data,
        "BarChart",
        "stacked, estimated series, cap, current, outlier, overlay",
    );
    {
        let hue = |h: f32| wgpu_gameui::color::oklch(0.68, 0.1, h, 1.0);
        let series = [
            BarSeries {
                name: "Cache read",
                color: hue(240.0),
                estimated: false,
            },
            BarSeries {
                name: "Input",
                color: hue(95.0),
                estimated: false,
            },
            BarSeries {
                name: "Thinking",
                color: hue(290.0),
                estimated: true,
            },
            BarSeries {
                name: "Output",
                color: hue(175.0),
                estimated: false,
            },
        ];
        let days: [[f64; 4]; 10] = [
            [800.0, 90.0, 40.0, 30.0],
            [1_100.0, 120.0, 60.0, 50.0],
            [0.0; 4],
            [600.0, 70.0, 20.0, 25.0],
            [1_400.0, 150.0, 90.0, 70.0],
            [900.0, 100.0, 50.0, 40.0],
            [2.0, 0.0, 0.0, 0.0],
            [1_250.0, 140.0, 80.0, 55.0],
            [700.0, 80.0, 30.0, 35.0],
            [1_000.0, 110.0, 70.0, 45.0],
        ];
        let labels = [
            "09-12", "09-13", "09-14", "09-15", "09-16", "09-17", "09-18", "09-19", "09-20",
            "09-21",
        ];
        let bars: Vec<Bar<'_>> = days
            .iter()
            .zip(labels)
            .enumerate()
            .map(|(i, (segments, label))| Bar {
                label,
                long_label: label,
                segments,
                reference: (i >= 7).then_some(1_800.0),
                current: i == 9,
            })
            .collect();
        let format = |v: f64| format!("{:.0}k", v);
        let chart = BarChart::new(&bars, &series, &format);
        let r = flow.cell(list, "Days, cap on the last three", 520.0, 250.0);
        // Bar 4 lit as if hovered, with the tooltip the pointer would
        // bring up beside it.
        chart
            .hovered(Some(4))
            .draw(r.x, r.y, r.width, list, &s, input);
        let tip = BarTooltip {
            index: 4,
            bar_left: r.x + r.width * 0.45,
            bar_right: r.x + r.width * 0.5,
            right_of_bar: true,
            top: r.y,
        };
        chart.draw_tooltip(&tip, PAGE, list, &s);

        let mut outlier = days;
        outlier[5] = [9_000.0, 600.0, 300.0, 200.0];
        let bars: Vec<Bar<'_>> = outlier
            .iter()
            .zip(labels)
            .map(|(segments, label)| Bar {
                label,
                long_label: label,
                segments,
                reference: None,
                current: false,
            })
            .collect();
        let r = flow.cell(list, "A lone outlier is broken", 360.0, 250.0);
        BarChart::new(&bars, &series, &format).draw(r.x, r.y, r.width, list, &s, input);
        let r = flow.cell(list, "Nothing in range", 300.0, 250.0);
        BarChart::new(&[], &series, &format).draw(r.x, r.y, r.width, list, &s, input);

        // An overlay on its own right axis: thinking's share of each day
        // (the usage card), hovered.
        let usage = usage_card();
        let think_series = [
            BarSeries {
                name: "Visible output",
                color: hue(160.0),
                estimated: false,
            },
            BarSeries {
                name: "Thinking",
                color: hue(300.0),
                estimated: true,
            },
        ];
        let think_bars: Vec<Bar<'_>> = usage
            .think
            .iter()
            .map(|day| Bar {
                label: &day.label,
                long_label: &day.long_label,
                segments: &day.segments,
                reference: None,
                current: day.current,
            })
            .collect();
        let shares: Vec<Option<f64>> = usage.think.iter().map(|day| day.share).collect();
        let share_overlay = |values| BarOverlay {
            label: "Thinking share",
            color: wgpu_gameui::color::oklch(0.86, 0.08, 300.0, 1.0),
            values,
            max: Some(1.0),
            format: &percent,
        };
        let chart = BarChart::new(&think_bars, &think_series, &tokens)
            .overlay(share_overlay(&shares))
            .height(130.0)
            .max_bar_width(18.0);
        let h = chart.measure_height(420.0, list, &s);
        let r = flow.cell(list, "Thinking share, right axis, hovered", 420.0, h);
        let over = InputState {
            mouse_x: r.x + r.width * 0.42,
            mouse_y: r.y + 60.0,
            ..Default::default()
        };
        let out = chart.draw(r.x, r.y, r.width, list, &s, &over);
        if let Some(tip) = out.tooltip {
            chart.draw_tooltip(&tip, PAGE, list, &s);
        }

        // Under an outlier the left axis breaks and the right doesn't;
        // D9 has no share (the states card).
        let states = states_card();
        let names: Vec<String> = (1..=12).map(|i| format!("D{i}")).collect();
        let bars: Vec<Bar<'_>> = states
            .bars
            .iter()
            .zip(&names)
            .map(|(segments, name)| Bar {
                label: name,
                long_label: name,
                segments,
                reference: None,
                current: false,
            })
            .collect();
        let chart = BarChart::new(&bars, &think_series, &tokens)
            .overlay(share_overlay(&states.share))
            .height(120.0)
            .max_bar_width(28.0);
        let h = chart.measure_height(740.0, list, &s);
        let r = flow.cell(list, "Overlay over an outlier, a day missing", 740.0, h);
        chart.draw(r.x, r.y, r.width, list, &s, input);
    }

    flow.section(
        list,
        Category::Data,
        "LineChart",
        "time axis, running point, gaps, 100k points, empty",
    );
    {
        let hue = |h: f32| wgpu_gameui::color::oklch(0.68, 0.1, h, 1.0);
        let whole = |v: f64| format!("{}", v.round());
        let line = |name, color, values| LineSeries {
            name,
            color,
            values,
            dots: false,
            area: false,
            estimated: false,
        };
        let usage = usage_card();
        let series = [
            LineSeries {
                area: true,
                ..line("Weekly window", hue(230.0), &usage.weekly)
            },
            LineSeries {
                dots: true,
                ..line("5-hour peak", hue(160.0), &usage.five)
            },
            LineSeries {
                estimated: true,
                ..line("Weekly · projected", hue(230.0), &usage.projected)
            },
        ];
        let chart = LineChart::new(&series, &percent)
            .x(&usage.x)
            .time(0)
            .current(29)
            .reference(1.0)
            .reference_label("limit")
            .height(170.0);
        let h = chart.measure_height(740.0, list, &s);
        let r = flow.cell(list, "Share of limit per day, hovered", 740.0, h);
        // The pointer over a day brings up its guide and tooltip.
        let over = InputState {
            mouse_x: r.x + r.width * 0.62,
            mouse_y: r.y + 60.0,
            ..Default::default()
        };
        let out = chart.draw(r.x, r.y, r.width, list, &s, &over);
        if let Some(tip) = out.tooltip {
            chart.draw_tooltip(&tip, PAGE, list, &s);
        }

        let names: Vec<String> = (1..=120).map(|i| format!("#{i}")).collect();
        let turns: Vec<String> = (1..=120).map(|i| format!("Turn {i}")).collect();
        let labels: Vec<&str> = names.iter().map(String::as_str).collect();
        let long: Vec<&str> = turns.iter().map(String::as_str).collect();
        let series = [LineSeries {
            area: true,
            ..line("Context", hue(200.0), &usage.context)
        }];
        let chart = LineChart::new(&series, &tokens)
            .labels(&labels)
            .long_labels(&long)
            .current(119)
            .reference(160e3)
            .reference_label("compacts at")
            .height(130.0)
            .legend(false);
        let h = chart.measure_height(360.0, list, &s);
        let r = flow.cell(list, "Context per turn, compactions", 360.0, h);
        chart.draw(r.x, r.y, r.width, list, &s, input);

        let states = states_card();
        let series = [LineSeries {
            dots: true,
            ..line("Requests / h", hue(230.0), &states.irregular)
        }];
        let chart = LineChart::new(&series, &whole)
            .x(&states.irregular_x)
            .time(0)
            .current(states.irregular.len() - 1)
            .height(110.0);
        let h = chart.measure_height(360.0, list, &s);
        let r = flow.cell(list, "Irregular samples, 12 h ticks", 360.0, h);
        chart.draw(r.x, r.y, r.width, list, &s, input);

        let series = [LineSeries {
            area: true,
            ..line("Daily cost", hue(160.0), &states.long)
        }];
        let chart = LineChart::new(&series, &whole)
            .x(&states.long_x)
            .time(0)
            .height(110.0);
        let h = chart.measure_height(360.0, list, &s);
        let r = flow.cell(list, "181 days, month ticks", 360.0, h);
        chart.draw(r.x, r.y, r.width, list, &s, input);

        let some = |v: &[i32]| -> Vec<Option<f64>> {
            v.iter()
                .map(|&v| (v >= 0).then_some(f64::from(v)))
                .collect()
        };
        // -1 is a gap.
        let sampled = some(&[
            4, 6, 5, 8, 9, -1, -1, 7, 6, 8, -1, 11, -1, 9, 10, 12, 11, 13, 12, 14,
        ]);
        let sparse = some(&[
            2, 3, 3, 4, 3, -1, -1, -1, 5, 4, 5, 6, 6, 5, -1, 7, 6, 7, 8, 8,
        ]);
        let gap_names: Vec<String> = (1..=20).map(|i| format!("#{i}")).collect();
        let gap_labels: Vec<&str> = gap_names.iter().map(String::as_str).collect();
        let series = [
            LineSeries {
                area: true,
                ..line("Sampled", hue(230.0), &sampled)
            },
            LineSeries {
                dots: true,
                ..line("Sparse", hue(160.0), &sparse)
            },
        ];
        let chart = LineChart::new(&series, &whole)
            .labels(&gap_labels)
            .height(120.0);
        let h = chart.measure_height(360.0, list, &s);
        let r = flow.cell(list, "Gaps break it, a lone point is a dot", 360.0, h);
        chart.draw(r.x, r.y, r.width, list, &s, input);

        let thousands = |i: f64| format!("{}k", (i / 1_000.0).round());
        let series = [LineSeries {
            area: true,
            ..line("Latency (ms)", hue(160.0), &states.dense)
        }];
        let chart = LineChart::new(&series, &whole)
            .x_format(&thousands)
            .height(120.0);
        let h = chart.measure_height(360.0, list, &s);
        let r = flow.cell(list, "100,000 points, min and max a column", 360.0, h);
        chart.draw(r.x, r.y, r.width, list, &s, input);

        let series = [line("Weekly", hue(230.0), &[])];
        let chart = LineChart::new(&series, &whole).height(90.0).legend(false);
        let h = chart.measure_height(360.0, list, &s);
        let r = flow.cell(list, "Nothing in range", 360.0, h);
        chart.draw(r.x, r.y, r.width, list, &s, input);

        let observations = [
            Some(0.20),
            Some(0.65),
            Some(0.30),
            None,
            Some(0.80),
            Some(0.45),
        ];
        let events = [
            wgpu_gameui::LineMarker {
                x: 1.0,
                label: "reset",
                detail: "Quota window restarted",
            },
            wgpu_gameui::LineMarker {
                x: 4.0,
                label: "retry",
                detail: "Request resumed",
            },
        ];
        let series = [line("Utilization", hue(200.0), &observations)];
        let chart = LineChart::new(&series, &percent)
            .step_after(true)
            .y_gutter(64.0)
            .markers(&events)
            .height(120.0)
            .legend(false);
        let h = chart.measure_height(360.0, list, &s);
        let r = flow.cell(list, "Held observations, gaps and time markers", 360.0, h);
        chart.draw(r.x, r.y, r.width, list, &s, input);

        let zeros = [Some(0.0); 7];
        let week = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
        let series = [line("Errors", hue(230.0), &zeros)];
        let chart = LineChart::new(&series, &whole)
            .labels(&week)
            .height(90.0)
            .legend(false);
        let h = chart.measure_height(360.0, list, &s);
        let r = flow.cell(list, "All zero", 360.0, h);
        chart.draw(r.x, r.y, r.width, list, &s, input);
    }

    flow.section(
        list,
        Category::Data,
        "ScatterPlot",
        "calibration in a well, flagged readings, median",
    );
    {
        let mut rnd = seeded(7);
        let times = [
            "Sep 25 09:12",
            "Sep 26 14:40",
            "Sep 27 11:05",
            "Sep 28 16:22",
            "Sep 29 10:48",
            "Sep 30 13:31",
            "Oct 1 15:02",
            "Oct 2 09:55",
            "Oct 3 17:16",
            "Oct 4 12:09",
            "Oct 5 10:33",
            "Oct 6 14:57",
            "Oct 7 11:44",
            "Oct 8 14:02",
        ];
        let readings: Vec<ScatterPoint<'_>> = times
            .iter()
            .enumerate()
            .map(|(i, tip)| {
                let flagged = i == 3 || i == 10;
                let y = if flagged {
                    70.0 + rnd() * 30.0
                } else {
                    34.0 + rnd() * 14.0
                };
                ScatterPoint {
                    x: i as f64 / (times.len() - 1) as f64,
                    y,
                    flagged,
                    tip: Some(tip),
                }
            })
            .collect();
        let mut fit: Vec<f64> = readings
            .iter()
            .filter(|p| !p.flagged)
            .map(|p| p.y)
            .collect();
        fit.sort_by(f64::total_cmp);
        let median = fit[fit.len() / 2];
        let per_point = |v: f64| format!("{v:.0} tok/pt");
        let ends = ["14 d ago", "now"];
        let plot = ScatterPlot::new(&readings, &per_point)
            .reference(median)
            .x_labels(&ends);
        let r = flow.cell(list, "Median, two flagged", 360.0, plot.measure_height());
        plot.draw(r.x, r.y, r.width, list, &s, input);

        let r = flow.cell(
            list,
            "A flagged reading hovered",
            360.0,
            plot.measure_height(),
        );
        // The pointer on reading 10, placed the way the plot places it:
        // inside the 1px border, 8px in and a 14px label column each side.
        let highest = readings.iter().map(|p| p.y).fold(median, f64::max);
        let max = nice_max(highest * 1.08) as f32;
        let inner = Rect::new(r.x + 1.0, r.y + 1.0, r.width - 2.0, SCATTER_HEIGHT - 2.0);
        let p = &readings[10];
        let over = InputState {
            mouse_x: inner.x + 22.0 + p.x as f32 * (inner.width - 44.0),
            mouse_y: inner.bottom() - 8.0 - p.y as f32 / max * (inner.height - 16.0),
            ..Default::default()
        };
        let out = plot.draw(r.x, r.y, r.width, list, &s, &over);
        if let Some(tip) = out.tooltip {
            plot.draw_tooltip(&tip, PAGE, list, &s);
        }

        let plot = ScatterPlot::new(&readings[..2], &per_point).x_labels(&ends);
        let r = flow.cell(list, "Too few to fit", 360.0, plot.measure_height());
        plot.draw(r.x, r.y, r.width, list, &s, input);
    }
}
