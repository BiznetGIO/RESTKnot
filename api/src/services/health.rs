use crate::{drivers::kafka::Producer, models::health::HealthAll};

pub async fn all(producer: &Producer) -> HealthAll {
    let broker_status = if producer.is_connected().await {
        "connected"
    } else {
        "not connected"
    };
    HealthAll {
        status: "running".into(),
        broker_status: broker_status.into(),
    }
}
