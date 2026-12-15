# NYC TaxiFare — Software Architecture

| Field | Value |
| --- | --- |
| Status | Proposed |
| Target release | v0.1.0 (MVP) |
| Author | Ben Samarji |
| Last updated | 2026-12-15 |
| Product and data contracts | [Requirements](requirements.md) |

## System overview

NYC TaxiFare runs as a single Rust CLI. It uses Polars for tabular processing and stores data and manifests in RustFS through the S3 API. One worker invocation processes one month. Docker runs the worker and gives RustFS a persistent volume. Analysts read the published Parquet through their query tool.

```mermaid
flowchart LR
    TLC["NYC TLC downloads"] -->|HTTPS| Ingest["Ingest"]
    Operator["Operator"] -->|CLI| Ingest
    Operator -->|CLI| Transform["Transform"]
    Operator -->|CLI| Aggregate["Aggregate"]
    Ingest --> Bronze[("Bronze")]
    Bronze --> Transform
    Transform --> Silver[("Silver")]
    Silver --> Aggregate
    Aggregate --> Gold[("Gold")]
    Gold --> Analyst["Analyst"]
```

The three stages are modules in the same binary. A shared storage module handles object reads, writes, and manifests. Pipeline rules operate on explicit inputs, which lets fixture tests exercise the core transformations independently of Docker and storage.

## Stage boundaries

| Stage | CLI input | Output and responsibilities |
| --- | --- | --- |
| Ingest | Release month, resolved through the TLC source configuration | Download the selected monthly Parquet and lookup CSV over HTTPS. Compute checksums and record the source URLs. Return the manifest that pins both objects. |
| Transform | Bronze manifest reference | Verify the input checksums and require compatible trip and lookup schemas. Read the needed columns, normalise pickup times and zones, and derive nullable duration and charge values. Write the cleaned Parquet with its manifest and quality counts. |
| Aggregate | Silver manifest reference | Check the silver schema, group rows by the product key, compute metrics, and verify key uniqueness and count reconciliation. Write the gold Parquet and manifest, then publish that version for the month. |

Treat source timestamps without an offset as New York local wall time. Derive the product key from that local time. For durations, resolve both timestamps to instants before subtracting them. If an endpoint is ambiguous or nonexistent during a clock change, leave the duration null. Repeated local clock hours share one group. Record input rows, rows excluded by the pickup-time rule, unknown zones, and excluded duration and charge observations in the silver manifest. The lookup resolves known zone names and is pinned so its changes cannot silently alter a rerun.

## Object identity and lineage

```text
bronze/tlc/yellow_trips/month=<YYYY-MM>/sha256=<hash>/source.parquet
bronze/tlc/taxi_zones/sha256=<hash>/source.csv
bronze/tlc/yellow_inputs/month=<YYYY-MM>/version=<id>/manifest.json
silver/yellow_trips/v1/month=<YYYY-MM>/version=<id>/trips.parquet
silver/yellow_trips/v1/month=<YYYY-MM>/version=<id>/manifest.json
gold/yellow_pickup_activity/v1/month=<YYYY-MM>/version=<id>/activity.parquet
gold/yellow_pickup_activity/v1/month=<YYYY-MM>/version=<id>/manifest.json
gold/yellow_pickup_activity/v1/month=<YYYY-MM>/current.json
runs/<run-id>.json
```

The bronze input manifest pins the release month and both source objects by checksum. Its identity comes from that month and the two checksums. The processed version ID is a fingerprint of the stage, month, upstream manifest ID, output schema version, processing build, and effective data configuration. A change to the source file, lookup, or processing rules therefore produces a distinct version. An identical run can reuse the completed version after checking its manifest and artifact integrity.

An artifact manifest records the input references, output key and checksum, schema and processing versions where applicable, and validation counts. A run record captures the invocation ID, stage, start and finish times, outcome, references, and errors. The CLI also emits structured logs to stderr so failures remain visible if object storage is unavailable. A hard interruption may leave no terminal run record, so publication state comes from the published pointer.

## Publication and recovery

Write immutable data objects first and their manifests after all writes and checks complete. For gold, update the month's `current.json` in a single object write as the final publication step. The pointer names the immutable gold manifest. Readers resolve one pointer per month and open the exact Parquet named in that manifest. A reader that has already resolved an older version can still open it after publication changes.

A failure before the pointer update leaves the previous publication readable. A retry can reuse a completed version or finish one that has unreferenced objects. If a pointer write has an uncertain outcome, read it back before retrying. Publish one job at a time per month in the MVP. Selecting a pinned silver revision for aggregation makes that revision the published version once the command succeeds. Publication is atomic per month.

## Local deployment and verification

Docker runs the short-lived CLI worker and a RustFS service with a persistent volume. The worker receives the endpoint, bucket, and credentials at runtime. Its temporary files can be discarded when it exits. Process one monthly file at a time and project only the columns each stage needs. Measure the January and February 2025 runs before deciding whether more elaborate execution is warranted.

Use fixtures to verify schema errors, eligibility rules, median calculation, and count reconciliation. Use the Docker deployment to verify the S3 publication sequence, restart persistence, and retry behaviour. The two real releases exercise the same pipeline with adjacent months and provide the first usable partitions for the analyst.
