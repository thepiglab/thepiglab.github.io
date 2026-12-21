//! Small charts for the notes pages. A project's Markdown holds the numbers in a
//! fenced `chart` block of TOML, and this draws them as HTML and SVG in the
//! site's own type and colours, so a figure never has to be made elsewhere.
//!
//! Give `[[bar]]` rows for a comparison, `x` and `[[series]]` for lines, or
//! `[[violin]]` rows to show how values spread, not just where the middle is.

use maud::{html, Markup};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Spec {
    title: String,
    /// A line under the title: who was measured, and which way is better.
    sub: Option<String>,
    /// The caveat printed under the figure.
    note: Option<String>,
    /// Printed after each value, and on the value axis of a line chart.
    unit: Option<String>,
    /// Decimal places for printed values.
    digits: Option<usize>,
    /// Where the value axis starts and ends. Bars start at zero unless told otherwise.
    from: Option<f64>,
    to: Option<f64>,
    /// What a value of `from` means, when it is not zero: "chance".
    from_label: Option<String>,
    #[serde(default)]
    bar: Vec<Bar>,
    #[serde(default)]
    x: Vec<f64>,
    x_label: Option<String>,
    #[serde(default)]
    series: Vec<Series>,
    /// Words to print under the x values in place of the numbers: "under 40".
    #[serde(default)]
    x_names: Vec<String>,
    #[serde(default)]
    violin: Vec<Violin>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Violin {
    label: String,
    detail: Option<String>,
    /// How common each value is, at evenly spaced points from `from` to `to`,
    /// largest 1. Made from the data, not drawn by hand.
    shape: Vec<f64>,
    /// The middle half of the values lies between these.
    low: f64,
    median: f64,
    high: f64,
    #[serde(default)]
    mark: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Bar {
    label: String,
    /// A quieter line under the label.
    detail: Option<String>,
    value: f64,
    /// Drawn in the hot colour: the row the text is about.
    #[serde(default)]
    mark: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Series {
    name: String,
    values: Vec<f64>,
    #[serde(default)]
    mark: bool,
}

/// Turn the TOML inside a `chart` block into a figure.
pub fn render(source: &str) -> Result<String, String> {
    let spec: Spec = toml::from_str(source).map_err(|e| format!("chart: {}", e.message()))?;
    let kinds = [!spec.bar.is_empty(), !spec.series.is_empty(), !spec.violin.is_empty()];
    let body = match kinds {
        [true, false, false] => bars(&spec)?,
        [false, true, false] => lines(&spec)?,
        [false, false, true] => violins(&spec)?,
        _ => {
            return Err(format!(
                "chart \"{}\": give one of [[bar]] rows, [[series]] or [[violin]] rows",
                spec.title
            ))
        }
    };
    Ok(html! {
        figure.chart {
            figcaption.chart__head {
                b.chart__title { (spec.title) }
                @if let Some(sub) = &spec.sub { span.chart__sub { (sub) } }
            }
            (body)
            @if let Some(note) = &spec.note { p.chart__note { (note) } }
        }
    }
    .into_string())
}

fn number(value: f64, digits: usize) -> String {
    format!("{value:.digits$}")
}

/// A number for an axis: as short as it can be written.
fn tick(value: f64) -> String {
    let text = format!("{value:.3}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".to_string()
    } else {
        text.to_string()
    }
}

fn bars(spec: &Spec) -> Result<Markup, String> {
    let digits = spec.digits.unwrap_or(2);
    let from = spec.from.unwrap_or(0.0);
    let top = spec.bar.iter().map(|b| b.value).fold(f64::MIN, f64::max);
    let to = spec.to.unwrap_or(top);
    if to <= from || spec.bar.iter().any(|b| b.value < from || b.value > to) {
        return Err(format!(
            "chart \"{}\": every value must lie between from and to",
            spec.title
        ));
    }
    let unit = spec.unit.as_deref().unwrap_or("");
    Ok(html! {
        ol.chart__bars {
            @for bar in &spec.bar {
                @let share = (bar.value - from) / (to - from) * 100.0;
                li.chart__row.chart__row--mark[bar.mark] {
                    span.chart__label {
                        (bar.label)
                        @if let Some(detail) = &bar.detail { small { (detail) } }
                    }
                    span.chart__track aria-hidden="true" { i style={ "width:" (number(share, 2)) "%" } {} }
                    b.chart__value { (number(bar.value, digits)) @if !unit.is_empty() { " " small { (unit) } } }
                }
            }
        }
        // A bar that does not start at zero has to say so.
        @if from != 0.0 {
            p.chart__axis aria-hidden="true" {
                span { (tick(from)) @if let Some(label) = &spec.from_label { " " (label) } }
                span { (tick(to)) }
            }
        }
    })
}

/// Round steps for an axis: about four of them between `from` and `to`.
fn step(from: f64, to: f64) -> f64 {
    let raw = (to - from) / 4.0;
    let size = 10f64.powf(raw.log10().floor());
    let unit = [1.0, 2.0, 2.5, 5.0, 10.0]
        .into_iter()
        .find(|m| m * size >= raw - f64::EPSILON)
        .unwrap_or(10.0);
    unit * size
}

fn lines(spec: &Spec) -> Result<Markup, String> {
    let points = spec.x.len();
    if points < 2 || spec.series.iter().any(|s| s.values.len() != points) {
        return Err(format!(
            "chart \"{}\": x needs two or more numbers and every series as many values",
            spec.title
        ));
    }
    let digits = spec.digits.unwrap_or(2);
    let all = || spec.series.iter().flat_map(|s| s.values.iter().copied());
    let from = spec.from.unwrap_or(0.0);
    let high = all().fold(f64::MIN, f64::max);
    let by = step(from, spec.to.unwrap_or(high));
    let to = spec.to.unwrap_or_else(|| (high / by).ceil() * by);
    if to <= from || all().any(|v| v < from) {
        return Err(format!(
            "chart \"{}\": every value must lie between from and to",
            spec.title
        ));
    }

    // The drawing is laid out on a fixed sheet and scaled to the column.
    let (width, height) = (640.0, 340.0);
    let (left, right, top, bottom) = (44.0, width - 168.0, 26.0, height - 46.0);
    let (x0, x1) = (spec.x[0], spec.x[points - 1]);
    let px = |x: f64| left + (x - x0) / (x1 - x0) * (right - left);
    let py = |y: f64| bottom - (y - from) / (to - from) * (bottom - top);
    let at = |v: f64| number(v, 1);

    let mut ticks = Vec::new();
    let mut value = (from / by).ceil() * by;
    while value <= to + by * 1e-6 {
        ticks.push(value);
        value += by;
    }

    // Each line is named at its right-hand end. Names that would collide are
    // moved apart, keeping their order.
    let mut names: Vec<(usize, f64)> = spec
        .series
        .iter()
        .enumerate()
        .map(|(i, s)| (i, py(s.values[points - 1])))
        .collect();
    names.sort_by(|a, b| a.1.total_cmp(&b.1));
    for i in 1..names.len() {
        if names[i].1 - names[i - 1].1 < 34.0 {
            names[i].1 = names[i - 1].1 + 34.0;
        }
    }
    let overflow = names.last().map_or(0.0, |last| (last.1 - bottom).max(0.0));
    for name in &mut names {
        name.1 -= overflow;
    }

    // The marked line is drawn last, so it lies on top where lines cross.
    let mut order: Vec<(usize, &Series)> = spec.series.iter().enumerate().collect();
    order.sort_by_key(|(_, series)| series.mark);

    let summary = spec
        .series
        .iter()
        .map(|s| {
            let values: Vec<String> = s.values.iter().map(|v| number(*v, digits)).collect();
            format!("{}: {}", s.name, values.join(", "))
        })
        .collect::<Vec<_>>()
        .join(". ");

    Ok(html! {
        svg.chart__plot viewBox={ "0 0 " (width) " " (height) } role="img" aria-label=(summary) {
            @if let Some(unit) = &spec.unit {
                text.chart__unit x=(left) y="12" { (unit) }
            }
            @for value in &ticks {
                line.chart__grid.chart__grid--base[*value == from] x1=(left) x2=(at(right)) y1=(at(py(*value))) y2=(at(py(*value))) {}
                text.chart__tick x=(left - 8.0) y=(at(py(*value) + 4.0)) text-anchor="end" { (tick(*value)) }
            }
            @for (i, x) in spec.x.iter().enumerate() {
                text.chart__tick x=(at(px(*x))) y=(at(bottom + 18.0)) text-anchor="middle" {
                    @if let Some(name) = spec.x_names.get(i) { (name) } @else { (tick(*x)) }
                }
            }
            @if let Some(label) = &spec.x_label {
                text.chart__unit x=(at((left + right) / 2.0)) y=(at(height - 4.0)) text-anchor="middle" { (label) }
            }
            @for (i, series) in order {
                @let path: Vec<String> = series.values.iter().zip(&spec.x).map(|(v, x)| format!("{},{}", at(px(*x)), at(py(*v)))).collect();
                @let name_y = names.iter().find(|n| n.0 == i).map_or(0.0, |n| n.1);
                g.chart__series.chart__series--mark[series.mark] {
                    polyline points=(path.join(" ")) {}
                    @for point in &path {
                        @let (cx, cy) = point.split_once(',').unwrap_or(("0", "0"));
                        circle cx=(cx) cy=(cy) r="3.5" {}
                    }
                    text.chart__name x=(at(right + 14.0)) y=(at(name_y + 1.0)) { (series.name) }
                    text.chart__last x=(at(right + 14.0)) y=(at(name_y + 15.0)) { (number(series.values[points - 1], digits)) }
                }
            }
        }
    })
}

fn violins(spec: &Spec) -> Result<Markup, String> {
    let digits = spec.digits.unwrap_or(2);
    let (from, to) = match (spec.from, spec.to) {
        (Some(from), Some(to)) if to > from => (from, to),
        _ => return Err(format!("chart \"{}\": violins need from and to", spec.title)),
    };
    for v in &spec.violin {
        if v.shape.len() < 2 || !(v.low <= v.median && v.median <= v.high) {
            return Err(format!(
                "chart \"{}\": {} needs a shape and low <= median <= high",
                spec.title, v.label
            ));
        }
    }
    let unit = spec.unit.as_deref().unwrap_or("");
    let rows = spec.violin.len() as f64;
    let (row, reach) = (58.0, 21.0);
    let (width, left, right, top) = (640.0, 196.0, 548.0, 6.0);
    let bottom = top + rows * row;
    let height = bottom + 40.0;
    let px = |x: f64| left + (x.clamp(from, to) - from) / (to - from) * (right - left);
    let at = |v: f64| number(v, 1);
    let by = step(from, to);
    let mut ticks = Vec::new();
    let mut value = (from / by).ceil() * by;
    while value <= to + by * 1e-6 {
        ticks.push(value);
        value += by;
    }
    let summary = spec
        .violin
        .iter()
        .map(|v| {
            format!(
                "{}: middle {}, middle half {} to {} {}",
                v.label,
                number(v.median, digits),
                number(v.low, digits),
                number(v.high, digits),
                unit
            )
        })
        .collect::<Vec<_>>()
        .join(". ");
    Ok(html! {
        svg.chart__plot.chart__violins viewBox={ "0 0 " (width) " " (at(height)) } role="img" aria-label=(summary) {
            @for value in &ticks {
                line.chart__grid x1=(at(px(*value))) x2=(at(px(*value))) y1=(at(top)) y2=(at(bottom)) {}
                text.chart__tick x=(at(px(*value))) y=(at(bottom + 18.0)) text-anchor="middle" { (tick(*value)) }
            }
            @if !unit.is_empty() {
                text.chart__unit x=(at((left + right) / 2.0)) y=(at(height - 2.0)) text-anchor="middle" { (unit) }
            }
            @for (i, v) in spec.violin.iter().enumerate() {
                @let cy = top + (i as f64 + 0.5) * row;
                @let n = v.shape.len() as f64 - 1.0;
                @let upper: Vec<String> = v.shape.iter().enumerate().map(|(k, d)| format!("{},{}", at(px(from + (to - from) * k as f64 / n)), at(cy - d.clamp(0.0, 1.0) * reach))).collect();
                @let lower: Vec<String> = v.shape.iter().enumerate().rev().map(|(k, d)| format!("{},{}", at(px(from + (to - from) * k as f64 / n)), at(cy + d.clamp(0.0, 1.0) * reach))).collect();
                g.chart__violin.chart__violin--mark[v.mark] {
                    text.chart__name x=(at(left - 16.0)) y=(at(cy - 1.0)) text-anchor="end" { (v.label) }
                    @if let Some(detail) = &v.detail {
                        text.chart__tick x=(at(left - 16.0)) y=(at(cy + 14.0)) text-anchor="end" { (detail) }
                    }
                    polygon.chart__shape points={ (upper.join(" ")) " " (lower.join(" ")) } {}
                    line.chart__middle x1=(at(px(v.low))) x2=(at(px(v.high))) y1=(at(cy)) y2=(at(cy)) {}
                    circle cx=(at(px(v.median))) cy=(at(cy)) r="5" {}
                    text.chart__last x=(at(right + 16.0)) y=(at(cy + 4.0)) {
                        (number(v.median, digits))
                        @if !unit.is_empty() { tspan.chart__tick { " " (unit) } }
                    }
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::{render, step, tick};

    #[test]
    fn violins_need_a_range_and_ordered_quartiles() {
        let good = "title = \"Gap\"\nunit = \"mm\"\nfrom = 0.0\nto = 4.0\n[[violin]]\nlabel = \"Nearest\"\nshape = [0.2, 1.0, 0.4, 0.1, 0.0]\nlow = 0.5\nmedian = 0.8\nhigh = 1.4\nmark = true\n";
        let html = render(good).unwrap();
        assert!(html.contains("<polygon"));
        assert!(html.contains("chart__violin--mark"));
        assert!(html.contains("Nearest: middle 0.80, middle half 0.50 to 1.40 mm"));
        assert!(render(&good.replace("to = 4.0\n", "")).is_err());
        assert!(render(&good.replace("median = 0.8", "median = 2.0")).is_err());
    }

    #[test]
    fn bars_are_scaled_between_from_and_to() {
        let html = render(
            "title = \"Error\"\nunit = \"mmHg\"\n[[bar]]\nlabel = \"No change\"\nvalue = 2.0\n[[bar]]\nlabel = \"Ours\"\nvalue = 1.0\nmark = true\n",
        )
        .unwrap();
        assert!(html.contains("width:100.00%"));
        assert!(html.contains("width:50.00%"));
        assert!(html.contains("chart__row--mark"));
        // Starting at zero needs no axis line.
        assert!(!html.contains("chart__axis"));
    }

    #[test]
    fn a_bar_that_does_not_start_at_zero_says_so() {
        let html = render(
            "title = \"AUROC\"\nfrom = 0.5\nto = 1.0\nfrom_label = \"chance\"\ndigits = 3\n[[bar]]\nlabel = \"Seizure\"\nvalue = 0.75\n",
        )
        .unwrap();
        assert!(html.contains("width:50.00%"));
        assert!(html.contains("0.5 chance"));
        assert!(html.contains("0.750"));
    }

    #[test]
    fn lines_need_a_value_for_every_x() {
        let good =
            "title = \"Error by horizon\"\nx = [15, 30, 60]\n[[series]]\nname = \"Model\"\nvalues = [1.0, 2.0, 3.0]\n";
        let html = render(good).unwrap();
        assert!(html.contains("<polyline"));
        assert!(html.contains("Model: 1.00, 2.00, 3.00"));
        assert!(render(&good.replace("[1.0, 2.0, 3.0]", "[1.0, 2.0]")).is_err());
    }

    #[test]
    fn problems_are_reported_not_drawn() {
        assert!(render("title = \"Nothing\"").is_err());
        assert!(render("title = \"Typo\"\ncolour = \"red\"\n[[bar]]\nlabel = \"a\"\nvalue = 1.0\n").is_err());
        assert!(render("title = \"Below\"\nfrom = 2.0\n[[bar]]\nlabel = \"a\"\nvalue = 1.0\n").is_err());
    }

    #[test]
    fn axis_steps_are_round() {
        assert_eq!(step(0.0, 3.2), 1.0);
        assert_eq!(step(0.0, 0.9), 0.25);
        assert_eq!(tick(2.50), "2.5");
        assert_eq!(tick(3.0), "3");
    }
}
