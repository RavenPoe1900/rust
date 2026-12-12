# Cola (queue)

> Lección [47 · Workers y colas](../../loco/lecciones/47-workers.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **cola** (*queue*) es una lista de trabajos pendientes: se añaden por un extremo y se procesan en orden por el otro. Si es **persistente** (guardada en Redis, PostgreSQL o SQLite), los trabajos no se pierden aunque el servidor se reinicie. En Loco se usa con `workers.mode: BackgroundQueue`.

## Ejemplos

```yaml
# config/development.yaml
workers:
  mode: BackgroundQueue      # o BackgroundAsync / ForegroundBlocking
queue:
  kind: Redis
  uri: redis://127.0.0.1
```

```bash
cargo loco start --worker    # proceso que solo consume la cola
```

## Para profundizar

Una cola de trabajos es un almacenamiento intermedio FIFO que desacopla a los productores (handlers que encolan) de los consumidores (workers). Permite absorber picos de carga, escalar los consumidores de forma independiente y sobrevivir a reinicios.

- **Modos en Loco**: `BackgroundQueue` (cola persistente en Redis, Postgres o SQLite, procesada por `cargo loco start --worker` o junto al servidor con `--all`), `BackgroundAsync` (tarea tokio en el mismo proceso, sin persistencia) y `ForegroundBlocking` (ejecución síncrona, ideal para tests).
- **Persistencia**: con `BackgroundAsync`, los jobs en curso se pierden si el proceso se reinicia.
- **Operación**: hay que vigilar la longitud de la cola y la edad del job más antiguo; un crecimiento sostenido indica que faltan workers. Los jobs que fallan repetidamente deben aislarse (*dead letter*) para inspeccionarlos.
- **Concurrencia**: `num_workers` controla cuántos jobs se procesan en paralelo por proceso.
