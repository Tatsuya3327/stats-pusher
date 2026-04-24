# Stats-Pusher

A high-performance Rust service that gathers system-level metrics (CPU per core, Memory, Disk I/O) and streams them to QuestDB using the InfluxDB Line Protocol (ILP).

## Overview

This project demonstrates how to handle high-frequency writes and time-series data modeling. The service polls system `/proc` files every 100ms, calculates deltas (where applicable), and batches the writes to QuestDB for optimal ingestion throughput.

**Features:**
- **High-Performance Async I/O**: Built with `tokio` to handle asynchronous file reading and interval timers.
- **InfluxDB Line Protocol (ILP)**: Uses the official `questdb-rs` library to efficiently serialize and transmit data over TCP.
- **Write Batching**: Accumulates metrics and flushes to the database in bulk to maximize throughput.
- **Dockerized**: Easy-to-deploy setup utilizing `docker-compose` to run both the database and the ingestion service seamlessly.

## Prerequisites

- [Docker](https://docs.docker.com/get-docker/)
- [Docker Compose](https://docs.docker.com/compose/install/)

## Getting Started

1. **Clone the repository:**
   Ensure you are in the project root directory where the `docker-compose.yml` file is located.

2. **Start the environment:**
   Use Docker Compose to build the Rust application and spin up the QuestDB container:
   ```bash
   docker-compose up --build
   ```
   *Note: The first run will take a few minutes as Docker downloads the Rust toolchain and compiles the application.*

3. **Verify Data Ingestion:**
   The `stats-pusher` service will immediately begin streaming data.
   - Open your browser and navigate to the QuestDB Web Console: [http://localhost:9000](http://localhost:9000)
   - You can query the ingested metrics using SQL. Try the following queries:
     ```sql
     -- View CPU usage over time
     SELECT * FROM cpu_stats ORDER BY timestamp DESC LIMIT 100;
     
     -- View Memory usage
     SELECT * FROM mem_stats ORDER BY timestamp DESC LIMIT 100;
     
     -- View Disk I/O activity
     SELECT * FROM disk_stats ORDER BY timestamp DESC LIMIT 100;
     ```

## Configuration

The application is configured via environment variables, which are set in the `docker-compose.yml` file:

- `QUESTDB_HOST`: The hostname of the QuestDB instance (Default: `questdb`).
- `QUESTDB_PORT`: The ILP TCP port for QuestDB (Default: `9009`).
- `PROC_DIR`: The path to the system's `procfs`. In Docker, we map the host's `/proc` to `/host/proc` so the service reads host-level metrics instead of container-level metrics (Default: `/host/proc`).

## Project Structure

- `Cargo.toml`: Rust project configuration and dependencies.
- `src/main.rs`: The entry point that sets up the `tokio` runtime, the QuestDB ILP client, and the main polling loop.
- `src/stats.rs`: Contains the logic to parse system files (`/proc/stat`, `/proc/meminfo`, `/proc/diskstats`) and calculate deltas.
- `Dockerfile`: Multi-stage build instructions to compile the Rust binary and package it in a minimal Linux image.
- `docker-compose.yml`: Orchestrates the QuestDB and `stats-pusher` containers, ensuring correct networking and volume mapping.
