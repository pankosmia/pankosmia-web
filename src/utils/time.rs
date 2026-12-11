use jiff::{Timestamp, Unit};

pub(crate) fn utc_now_timestamp_string() -> String {
    Timestamp::now()
        .round(Unit::Second)
        .unwrap()
        .strftime("%Y-%m-%dT%H:%M:%S.000Z")
        .to_string()
}
