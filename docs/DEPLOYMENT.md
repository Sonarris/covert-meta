# Enterprise Container Deployment (`covert-meta`)
- **Bind Address:** `127.0.0.1:9093` (`covert-meta --serve 127.0.0.1:9093`).
- **Endpoints:** `GET /health`, `GET /openapi.json`, and `POST /batch` (runs zero-copy `mmap` multi-container injection + atomic batch rename inside `/data`).
