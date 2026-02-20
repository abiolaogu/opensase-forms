# opensase-forms

Self-hosted Forms system built with Rust.

## Quick Start

```bash
docker-compose up -d
curl http://localhost:8087/health
```

## Configuration

| Variable | Description | Default |
|----------|-------------|---------|
| `DATABASE_URL` | PostgreSQL URL | Required |
| `PORT` | Service port | `8087` |
| `NATS_URL` | NATS server | Optional |

## API Endpoints

- `GET /health` - Health check
- `GET /api/v1/*` - API endpoints

## Development

```bash
cp .env.example .env
cargo run
```

## License

MIT OR Apache-2.0

## Billyronks Sovereign Standardization

- Vertical: **RegOps**
- Benchmark targets: **Vanta, Drata**
- Event backbone: **Apache Pulsar** (`eventing/pulsar/topics.yaml`)
- Observability/search: **Quickwit** (`observability/quickwit/index-config.yaml`)
- Harvester HCI baseline: **Mayastor/Vitastor-compatible** storage contracts (`infrastructure/kubernetes/harvester/storage-baseline.yaml`)
- Autonomous expansion target: **Continuous control evidence graph with auto-remediation workflows**
