# NYC TaxiFare — Requirements

| Field | Value |
| --- | --- |
| Status | Draft |
| Target release | v0.1.0 (MVP) |
| Author | Ben Samarji |
| Last updated | 2026-12-15 |
| Design | [Software architecture](architecture.md) |

## Product goal

NYC TaxiFare is a CLI that turns recurring NYC Taxi and Limousine Commission (TLC) Yellow Taxi trip releases into queryable datasets. The first product, **Yellow Taxi pickup activity**, answers where and when recorded trips start and how typical trip duration and passenger charges vary across pickup zones and times.

An operator can process or reprocess a specific release. An analyst can read the published Parquet for a month, compare it with other months, and trace its figures back to the TLC files and the rules used to process them.

## MVP scope

- Process the January and February 2025 Yellow Taxi Parquet releases. Use the TLC Taxi Zone Lookup CSV as a versioned input. The operator selects one month per run.
- Preserve original files, produce a thin trip-level dataset, and publish one pickup-activity table per month.
- Run locally in Linux containers with Docker and S3-compatible RustFS storage. Allow each pipeline stage to run independently.
- Route and airport summaries, additional taxi fleets, historical backfills, scheduling, public APIs, and dashboards are outside v0.1.0.

Source references are the [TLC trip downloads and zone lookup](https://www.nyc.gov/site/tlc/about/tlc-trip-record-data.page) and the [Yellow Taxi data dictionary](https://www.nyc.gov/assets/tlc/downloads/pdf/data_dictionary_trip_records_yellow.pdf).

## Data contracts

### Source and cleaned trips

Preserve the downloaded Parquet and lookup CSV byte for byte. The required trip columns are `tpep_pickup_datetime`, `tpep_dropoff_datetime`, `PULocationID`, and `total_amount`. A missing required column or an incompatible column type fails the release. Additional columns may be present.

The cleaned dataset contains one row per source record with a usable local pickup timestamp in the selected month. Keep the pickup timestamp, the pickup zone ID, and nullable duration and recorded charge. Retain eligible records with missing or unmapped zone IDs in a single unknown-zone group. Publish the number of rows excluded by the pickup-time rule and the number assigned to the unknown-zone group.

### Published pickup activity

Each row represents one observed combination of New York local pickup date, hour of day (0–23), and pickup zone. Those three fields form the unique key. The product label for the unknown-zone group is `Unknown`. Hours with zero eligible records have no row. The date lets analysts derive weekdays and weekends without changing the aggregation.

| Field | Meaning |
| --- | --- |
| `pickup_date`, `pickup_hour`, `pickup_zone_id` | Local pickup date, local clock hour, and TLC zone ID. Reserve ID `0` for the unknown-zone group. |
| `pickup_zone_name` | Name from the pinned lookup, or `Unknown` for ID `0`. |
| `trip_count` | Number of cleaned trip records in the group. |
| `duration_sample_count`, `median_duration_minutes` | Count and median of positive durations derived from pickup and drop-off timestamps. Exclude missing, ambiguous, or invalid times from the duration metric when they prevent calculating elapsed time. |
| `charge_sample_count`, `median_total_charge_usd` | Count and median of finite, non-negative `total_amount` values. These are recorded passenger charges in US dollars and exclude cash tips. |

A trip can contribute to the trip count even if either median excludes it. Each median is null when its sample count is zero. For an even sample count, use the arithmetic mean of the two middle values. Trip counts describe recorded pickups.

## Behaviour and acceptance

| ID | Requirement | Acceptance check |
| --- | --- | --- |
| FR-ING-001 | Fetch the requested TLC month and the zone lookup. Store the original bytes, source URLs, and SHA-256 checksums. | Compare stored and downloaded bytes. A failed or incomplete download yields a non-zero exit and does not publish a new input manifest. |
| FR-TRN-001 | Validate pinned trip and lookup inputs and write the cleaned trip Parquet. | A fixture with a missing required column fails. A fixture with an out-of-month pickup, an unmapped zone, and invalid metric values produces the expected rows and counts. |
| FR-AGG-001 | Publish one monthly pickup-activity Parquet from a specified cleaned dataset. | Compare the output with the row grain, metrics, and worked example in this document. The sum of `trip_count` equals the cleaned trip row count, including unknown zones. |
| FR-EXE-001 | Run each stage from explicit inputs and report its outcome. | Run transform and aggregate independently using existing manifests. Successful runs return zero and report the output reference. Failed runs return non-zero and identify the failed stage and input. |
| NFR-001 | Reuse completed artifacts for identical inputs and preserve distinct source revisions. | Repeat a run and confirm that it reuses its artifacts. Change the source bytes for the same month and confirm the old input and output can still be read. |
| NFR-002 | Trace a published partition to its exact source revisions, processing version, and configuration. | Follow the manifests back to both source files, verify their checksums, and reproduce logically equivalent output from the pinned inputs. |
| NFR-003 | Keep incomplete output out of the published dataset. | Interrupt a write before publication. The previous monthly version remains readable, or the month remains unpublished on a first run. Retrying completes publication. |
| NFR-004 | Preserve audit metadata and datasets after the worker container exits. | Restart the local stack and use the persisted manifests to locate and read a previously published partition. |

**Worked example.** Three eligible trips in one zone and hour have durations of 5 minutes, 15 minutes, and an invalid duration. Their recorded charges are $8, $12, and −$4. The published row has a trip count of 3, a duration sample count of 2 and median of 10 minutes, and a charge sample count of 2 and median of $10.

## Definition of done

- [ ] The acceptance checks pass on fixtures and both real months run end to end through the Docker deployment.
- [ ] An analyst can load both monthly partitions and verify a selected zone-hour against the underlying trip rows.
- [ ] The run documentation shows how to invoke each stage, find the published dataset, and rerun a pinned revision.
- [ ] The reference run records elapsed time, peak memory, and temporary disk usage for the two months, along with host and container limits. Use those measurements to establish future performance targets.
