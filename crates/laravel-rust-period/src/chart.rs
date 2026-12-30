use super::*;
use std::io::{self, Write};

/// One labelled sequence in a Dataset.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Row {
    /// Printed label.
    pub label: String,
    /// Periods drawn on the same line.
    pub item: Sequence,
}
/// Ordered chart rows. Append or extend the inner vector.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Dataset(pub Vec<Row>);
impl Dataset {
    /// Return the outer interval, ignoring empty rows.
    pub fn length(&self) -> Option<Period> {
        self.0
            .iter()
            .flat_map(|r| r.item.0.iter().copied())
            .reduce(Period::merge)
    }
    /// Measure labels in bytes like Dataset::labelMaxLength.
    pub fn label_max_length(&self) -> usize {
        self.0.iter().map(|r| r.label.len()).max().unwrap_or(0)
    }
    /// Pair each sequence with a generated label.
    pub fn from_items(items: Vec<Sequence>, labels: &Labels) -> Result<Self> {
        let names = labels.generate(items.len())?;
        Ok(Self(
            names
                .into_iter()
                .zip(items)
                .map(|(label, item)| Row { label, item })
                .collect(),
        ))
    }
}
/// Padding side, matching PHP str_pad.
#[derive(Clone, Copy, Debug, Default)]
pub enum Alignment {
    /// Pad before the label.
    #[default]
    Left,
    /// Pad after the label.
    Right,
    /// Pad both sides.
    Center,
}
/// Plain text Gantt chart settings.
#[derive(Debug, Clone)]
pub struct ChartConfig {
    /// Number of time columns.
    pub width: usize,
    /// Number of spaces before each label.
    pub margin: usize,
    /// Number of spaces after each label.
    pub gap: usize,
    /// Label padding side.
    pub alignment: Alignment,
    /// Included start, excluded start, included end, excluded end, body and space.
    pub symbols: [char; 6],
}
impl Default for ChartConfig {
    fn default() -> Self {
        Self {
            width: 60,
            margin: 1,
            gap: 1,
            alignment: Alignment::Left,
            symbols: ['[', '(', ']', ')', '-', ' '],
        }
    }
}
impl ChartConfig {
    /// Write the dataset a row at a time, retaining writer errors.
    pub fn stroke(&self, d: &Dataset, mut w: impl Write) -> io::Result<()> {
        let invalid = || io::Error::new(io::ErrorKind::InvalidInput, "invalid chart dimensions or label");
        let size = d.label_max_length();
        if self.width == 0
            || self.width > 4096
            || self.margin > 4096
            || self.gap > 4096
            || size > 4096
            || d.0.len() > 10000
        {
            return Err(invalid());
        }
        let span = d.length();
        let length = span.map_or(1, Period::time_duration);
        if length == 0 {
            return Err(invalid());
        }
        let start = span.map_or(0, |p| p.start.timestamp());
        let unit = self.width as f64 / length as f64;
        let mut budget = 16_000_000usize;
        let [si, se, ei, ee, body, space] = self.symbols;
        for row in &d.0 {
            budget = budget
                .checked_sub(size + self.margin + self.gap + self.width)
                .ok_or_else(invalid)?;
            if row.label.contains(['\n', '\r', '\x1b']) {
                return Err(invalid());
            }
            let pad = size - row.label.len();
            let left = match self.alignment {
                Alignment::Left => pad,
                Alignment::Right => 0,
                Alignment::Center => pad / 2,
            };
            let mut line = vec![space; self.width];
            for p in &row.item.0 {
                let a = (((p.start.timestamp() - start) as f64 * unit).floor() as usize).min(self.width - 1);
                let b =
                    (((p.end.timestamp() - start) as f64 * unit).ceil() as usize).clamp(a + 1, self.width);
                budget = budget.checked_sub(b - a).ok_or_else(invalid)?;
                line[a..b].fill(body);
                line[a] = if p.b.is_start_included() { si } else { se };
                line[b - 1] = if p.b.is_end_included() { ei } else { ee };
            }
            writeln!(
                w,
                "{}{}{}{}",
                " ".repeat(self.margin + left),
                row.label,
                " ".repeat(self.gap + pad - left),
                line.iter().collect::<String>()
            )?;
        }
        Ok(())
    }
}
/// Decimal, Roman and Latin labels with optional AffixLabel and ReverseLabel behaviour.
#[derive(Default, Debug, Clone)]
pub struct Labels {
    /// Initial number.
    pub start: i32,
    /// Initial ASCII letters instead of a number.
    pub latin: String,
    /// Display numbers as Roman numerals.
    pub roman: bool,
    /// Use lowercase Roman numerals.
    pub lower: bool,
    /// Reverse the generated labels.
    pub reverse: bool,
    /// Text before each label.
    pub prefix: String,
    /// Text after each label.
    pub suffix: String,
}
impl Labels {
    /// Apply Roman letter case and affixes to an existing label.
    pub fn format(&self, label: &str) -> Result<String> {
        if self.prefix.len() > 128 || self.suffix.len() > 128 || label.len() > 4096 {
            return Err(Error::Limit);
        }
        if self.prefix.contains(['\r', '\n']) || self.suffix.contains(['\r', '\n']) {
            return Err(Error::Format);
        }
        let mut text = label.to_owned();
        if self.roman && self.latin.is_empty() {
            if self.lower {
                text.make_ascii_lowercase()
            } else {
                text.make_ascii_uppercase()
            }
        }
        Ok(format!("{}{text}{}", self.prefix, self.suffix))
    }

    /// Generate at most 10,000 labels.
    pub fn generate(&self, n: usize) -> Result<Vec<String>> {
        if n > 10000
            || self.latin.len() > 128
            || self.prefix.len() > 128
            || self.suffix.len() > 128
            || self.start.unsigned_abs() > 1000000
        {
            return Err(Error::Limit);
        }
        let mut letters = self.latin.as_bytes().to_vec();
        if !letters.iter().all(u8::is_ascii_alphabetic) {
            return Err(Error::Format);
        }
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let mut value = self.start + i as i32;
            let label = if !letters.is_empty() {
                let s = String::from_utf8(letters.clone()).map_err(|_| Error::Format)?;
                for j in (0..letters.len()).rev() {
                    if !matches!(letters[j], b'Z' | b'z') {
                        letters[j] += 1;
                        break;
                    }
                    letters[j] -= 25;
                    if j == 0 {
                        letters.insert(0, letters[0])
                    }
                }
                s
            } else if self.roman {
                if value > 3999 {
                    return Err(Error::Format);
                }
                let mut s = String::new();
                for (num, symbol) in [
                    (1000, "M"),
                    (900, "CM"),
                    (500, "D"),
                    (400, "CD"),
                    (100, "C"),
                    (90, "XC"),
                    (50, "L"),
                    (40, "XL"),
                    (10, "X"),
                    (9, "IX"),
                    (5, "V"),
                    (4, "IV"),
                    (1, "I"),
                ] {
                    while value >= num {
                        value -= num;
                        s.push_str(symbol)
                    }
                }
                s
            } else {
                value.to_string()
            };
            out.push(self.format(&label)?)
        }
        if self.reverse {
            out.reverse()
        }
        Ok(out)
    }
}
