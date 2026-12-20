#[cfg(feature = "jiff")]
pub type Moment = jiff::Timestamp;
#[cfg(not(feature = "jiff"))]
pub type Moment = String;

#[cfg(feature = "jiff")]
pub fn rendered(value: &Moment) -> String {
    value.strftime("%Y-%m-%dT%H:%M:%S%.3f%z").to_string()
}

#[cfg(not(feature = "jiff"))]
pub fn rendered(value: &Moment) -> String {
    value.clone()
}

pub fn rendered_option(value: &Option<Moment>) -> Option<String> {
    value.as_ref().map(rendered)
}
