use opentelemetry::trace::TracerProvider;
use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_otlp::{LogExporter, MetricExporter, SpanExporter};
use opentelemetry_sdk::{
    Resource, logs::SdkLoggerProvider, metrics::SdkMeterProvider, trace::SdkTracerProvider,
};
use tracing::Subscriber;
use tracing_subscriber::filter::filter_fn;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::{EnvFilter, Layer, Registry, fmt};

const SERVICE_NAME: &str = "axum_toasty";

/// OTLP exporters for traces, logs and metrics (Tempo, Loki and Mimir on Grafana Cloud).
pub struct OtelProviders {
    tracer: SdkTracerProvider,
    logger: SdkLoggerProvider,
    meter: SdkMeterProvider,
}

impl OtelProviders {
    /// Built only when `OTEL_EXPORTER_OTLP_ENDPOINT` is set; endpoint, headers and
    /// resource attributes come from the standard `OTEL_*` variables.
    pub fn from_env() -> eyre::Result<Option<Self>> {
        if !std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT").is_ok_and(|v| !v.is_empty()) {
            return Ok(None);
        }
        let mut resource = Resource::builder();
        if std::env::var("OTEL_SERVICE_NAME").is_err() {
            resource = resource.with_service_name(SERVICE_NAME);
        }
        let resource = resource.build();

        let tracer = SdkTracerProvider::builder()
            .with_batch_exporter(SpanExporter::builder().with_http().build()?)
            .with_resource(resource.clone())
            .build();
        let logger = SdkLoggerProvider::builder()
            .with_batch_exporter(LogExporter::builder().with_http().build()?)
            .with_resource(resource.clone())
            .build();
        let meter = SdkMeterProvider::builder()
            .with_periodic_exporter(MetricExporter::builder().with_http().build()?)
            .with_resource(resource)
            .build();
        opentelemetry::global::set_meter_provider(meter.clone());

        Ok(Some(Self {
            tracer,
            logger,
            meter,
        }))
    }

    /// Flushes whatever is still buffered.
    pub fn shutdown(&self) {
        let _ = self.tracer.shutdown();
        let _ = self.logger.shutdown();
        let _ = self.meter.shutdown();
    }
}

pub fn get_subscriber(
    log_dir: &str,
    echo_sql: bool,
    otel: Option<&OtelProviders>,
) -> impl Subscriber + Sync + Send {
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let env_filter = with_sql_filter(env_filter, echo_sql);

    // Keep console logs compact for local readability; file logs retain structured details.
    let console_layer = fmt::layer()
        .compact()
        .with_target(true)
        .with_ansi(true)
        .with_writer(std::io::stdout);

    // File output with JSON format
    let file_writer = tracing_appender::rolling::daily(log_dir, "app.log");
    let file_layer = fmt::layer()
        .json()
        .with_ansi(false)
        .with_writer(file_writer);

    let otel_layers = otel.map(|providers| {
        let traces = tracing_opentelemetry::layer()
            .with_tracer(providers.tracer.tracer(SERVICE_NAME))
            .with_filter(tracing_subscriber::filter::LevelFilter::INFO);
        // The exporter's own HTTP client must not feed its logs back into the exporter.
        let logs =
            OpenTelemetryTracingBridge::new(&providers.logger).with_filter(filter_fn(|meta| {
                *meta.level() <= tracing::Level::INFO
                    && !["opentelemetry", "hyper", "h2", "reqwest", "tower"]
                        .iter()
                        .any(|prefix| meta.target().starts_with(prefix))
            }));
        traces.and_then(logs)
    });

    Registry::default()
        .with(env_filter)
        .with(console_layer)
        .with(file_layer)
        .with(otel_layers)
}

pub fn with_sql_filter(env_filter: EnvFilter, echo_sql: bool) -> EnvFilter {
    if echo_sql {
        env_filter
            .add_directive("toasty::query=debug".parse().unwrap())
            .add_directive("toasty_driver_postgresql=debug".parse().unwrap())
            .add_directive("toasty_driver_sqlite=debug".parse().unwrap())
    } else {
        env_filter
            .add_directive("toasty::query=off".parse().unwrap())
            .add_directive("toasty_driver_postgresql=off".parse().unwrap())
            .add_directive("toasty_driver_sqlite=off".parse().unwrap())
    }
}

pub fn init_subscriber(subscriber: impl Subscriber + Send + Sync) {
    tracing::subscriber::set_global_default(subscriber).expect("Failed to set global subscriber");
}
