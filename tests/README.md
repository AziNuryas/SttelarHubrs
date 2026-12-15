# Tests

| Isi | Cara jalan |
|---|---|
| Unit/integration Rust | `cargo test --workspace` |
| Gerbang lengkap | `scripts/ci-local.sh` (fmt + clippy -D warnings + test + cek wasm bila dx ada) |
| E2E HTTP (`e2e_all.py`) | butuh server + Postgres dengan dua user uji (lihat bawah) |

## E2E lokal via docker (stack manual, terbukti)

Plugin `docker compose` mungkin tidak ada di semua mesin; urutan manualnya:

```bash
# dari root repo
docker build -t stellarhub-server:dev .
docker network create shnet
docker run -d --name shdb --network shnet \
  -e POSTGRES_PASSWORD=test \
  -v "$PWD/docker/init:/docker-entrypoint-initdb.d:ro" \
  -v "$PWD/migrations:/migrations:ro" postgres:16-alpine
docker run -d --name shsrv --network shnet \
  -e DATABASE_URL=postgres://postgres:test@shdb:5432/postgres \
  -e SUPABASE_JWT_SECRET=test-secret-hs -p 18081:8080 stellarhub-server:dev
docker exec shdb psql -U postgres -q -c \
  "insert into auth.users(id,email) values
   ('11111111-1111-1111-1111-111111111111','a@test.id'),
   ('22222222-2222-2222-2222-222222222222','b@test.id');"
python3 tests/e2e_all.py        # env: E2E_BASE, E2E_JWT_SECRET, E2E_USER_A/B
docker rm -f shdb shsrv && docker network rm shnet
```

Di mesin dengan compose plugin: `docker compose up --build` menjalankan
ketiganya (db ter-init otomatis lewat `docker/init`), lalu skrip yang sama
dengan `E2E_BASE=http://127.0.0.1:8080`.
