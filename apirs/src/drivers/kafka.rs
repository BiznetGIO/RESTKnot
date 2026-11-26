//! Publishes Knot commands for the agents to apply.

use std::time::Duration;

use rdkafka::{
    ClientConfig,
    producer::{FutureProducer, FutureRecord, Producer as _},
};
use serde::Serialize;

/// How long to wait for the broker to acknowledge a message.
const DELIVERY_TIMEOUT: Duration = Duration::from_secs(10);

/// How long the health check waits for the brokers, same as v0.7.
const HEALTH_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Clone)]
pub struct Producer {
    inner: FutureProducer,
    topic: String,
}

impl Producer {
    /// Connects lazily: brokers are only contacted on the first send.
    pub fn new(brokers: &[String], topic: String) -> Result<Self, crate::Error> {
        let inner = ClientConfig::new()
            .set("bootstrap.servers", brokers.join(","))
            .set(
                "message.timeout.ms",
                DELIVERY_TIMEOUT.as_millis().to_string(),
            )
            .create()?;
        Ok(Self { inner, topic })
    }

    /// Whether a broker answers a metadata request within [`HEALTH_TIMEOUT`].
    pub async fn is_connected(&self) -> bool {
        let producer = self.inner.clone();
        // `fetch_metadata` blocks, so keep it off the async workers.
        let result = tokio::task::spawn_blocking(move || {
            producer.client().fetch_metadata(None, HEALTH_TIMEOUT)
        })
        .await;
        match result {
            Ok(Ok(metadata)) => !metadata.brokers().is_empty(),
            Ok(Err(err)) => {
                tracing::warn!("Kafka health check failed: {err}");
                false
            }
            Err(err) => {
                tracing::error!("Kafka health check task failed: {err}");
                false
            }
        }
    }

    /// Send `message` as JSON and wait until the broker has it.
    ///
    /// Messages are keyed by zone so all commands for one zone land on the same
    /// partition and the agent applies them in order (e.g. unset before set).
    pub async fn send(&self, zone: &str, message: &impl Serialize) -> Result<(), crate::Error> {
        let payload = serde_json::to_vec(message)
            .map_err(|err| crate::Error::Internal(format!("can't encode Kafka message: {err}")))?;
        let record = FutureRecord::to(&self.topic).key(zone).payload(&payload);
        self.inner
            .send(record, DELIVERY_TIMEOUT)
            .await
            .map_err(|(err, _)| {
                tracing::error!("Kafka delivery failed: {err}");
                crate::Error::Internal(format!("Kafka delivery failed: {err}"))
            })?;
        Ok(())
    }
}
