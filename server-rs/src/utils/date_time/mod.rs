use crate::error::Error;
use chrono::{DateTime, Local, NaiveDate, Utc};

pub fn format_datetime(time: &DateTime<Utc>, has_time: bool) -> String {
    if has_time {
        time.with_timezone(&Local)
            .format("%Y-%m-%d %H:%M:%S")
            .to_string()
    } else {
        time.with_timezone(&Local).format("%Y-%m-%d").to_string()
    }
}

pub fn format_datetime_delimiter(time: &DateTime<Utc>, delimiter: &str, has_time: bool) -> String {
    let full_format = format!("%Y{}%m{}%d %H:%M:%S", delimiter, delimiter);
    let format = format!("%Y{}%m{}%d", delimiter, delimiter);
    if has_time {
        time.with_timezone(&Local).format(&full_format).to_string()
    } else {
        time.with_timezone(&Local).format(&format).to_string()
    }
}

pub fn from_string_to_date(str: &str, fmt: &str) -> Result<DateTime<Utc>, Error> {
    let naive_date = NaiveDate::parse_from_str(str, fmt)
        .map_err(|_| Error::InvalidArgument("请检查日期格式是否正确".to_string()))?;

    let naive_datetime = naive_date
        .and_hms_opt(0, 0, 0)
        .ok_or_else(|| Error::InvalidArgument("请检查日期是否正确".to_string()))?;
    Ok(DateTime::<Utc>::from_naive_utc_and_offset(
        naive_datetime,
        Utc,
    ))
}
