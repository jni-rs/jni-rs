use jni::JValue;
use log::{Level, LevelFilter, Log, Metadata, Record};
use std::sync::Mutex;

struct Capture;

static CAPTURE: Capture = Capture;
static RECORDS: Mutex<Vec<String>> = Mutex::new(Vec::new());

impl Log for Capture {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.level() <= Level::Trace
    }

    fn log(&self, record: &Record<'_>) {
        if self.enabled(record.metadata()) {
            RECORDS.lock().unwrap().push(format!("{}", record.args()));
        }
    }

    fn flush(&self) {}
}

#[test]
fn primitive_values_can_be_traced_without_reading_inactive_union_bytes() {
    assert_eq!(log::STATIC_MAX_LEVEL, LevelFilter::Trace);
    log::set_logger(&CAPTURE).unwrap();
    log::set_max_level(LevelFilter::Trace);

    for value in [
        JValue::Byte(7),
        JValue::Char(7),
        JValue::Short(7),
        JValue::Int(7),
        JValue::Long(7),
        JValue::Bool(true),
        JValue::Float(7.0),
        JValue::Double(7.0),
        JValue::Void,
    ] {
        let _raw = value.as_jni();
    }

    assert_eq!(
        *RECORDS.lock().unwrap(),
        [
            "converted Byte(7) to jvalue",
            "converted Char(7) to jvalue",
            "converted Short(7) to jvalue",
            "converted Int(7) to jvalue",
            "converted Long(7) to jvalue",
            "converted Bool(true) to jvalue",
            "converted Float(7.0) to jvalue",
            "converted Double(7.0) to jvalue",
            "converted Void to jvalue",
        ]
    );
}
