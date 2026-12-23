is# Benchmark Baselines

This folder stores versioned JSON performance baselines for the Stellar-K8s
operator. The files capture benchmark metrics, test environments, and
regression thresholds used to compare future performance.

- [`crd-performance-v0.1.0.json`](./crd-performance-v0.1.0.json) — Records CRD validation, Helm rendering, operator API, and reconciliation metrics with regression thresholds for each area.
- [`helm-rendering-v0.1.0.json`](./helm-rendering-v0.1.0.json) — Records Helm chart rendering duration, throughput, and regression thresholds for the `stellar-operator` chart.
- [`operator-api-v0.1.0.json`](./operator-api-v0.1.0.json) — Records operator API request rates, latency, error rates, and regression thresholds.
- [`v0.1.0.json`](./v0.1.0.json) — Contains the general operator performance baseline, including TPS, HTTP, reconciliation, API, health-check, CRD-operation, and error-rate metrics with thresholds.
- [`webhook-v0.1.0.json`](./webhook-v0.1.0.json) — Records validation and mutation webhook latency, throughput, error rates, thresholds, and Go webhook comparison data.
