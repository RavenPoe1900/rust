# Job (trabajo)

> Lección [47 · Workers y colas](../../loco/lecciones/47-workers.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **job** (trabajo) es una tarea concreta que se deja encargada para hacerla **después** de responder al cliente, junto con los datos que necesita: "enviar el informe de stock bajo con umbral 5 a jefe@tienda.com". En Loco, los datos van en un struct `WorkerArgs` y el trabajo se encarga con `Worker::perform_later(&ctx, args)`.

## Ejemplos

```rust
async fn crear_pedido(State(ctx): State<AppContext>) -> Result<Response> {
    // ... guardar el pedido ...
    EnviarFactura::perform_later(&ctx, FacturaArgs { pedido_id: 42 }).await?;
    format::json("pedido creado") // responde ya; la factura se hace después
}
```

## Para profundizar

Un job es un mensaje persistido en una cola que contiene la identificación del worker y sus **argumentos serializados** (JSON). Representa una unidad de trabajo pendiente.

- **Encolado**: `Worker::perform_later(&ctx, args)`, cuyo comportamiento depende del modo configurado (cola real, tarea en el mismo proceso o ejecución inmediata).
- **Argumentos**: deben ser pequeños y serializables. Se pasan **identificadores**, no entidades completas (`pedido_id`, no el pedido), para que el worker lea el estado actual en lugar de una copia obsoleta.
- **Consistencia transaccional**: encolar un job dentro de una transacción de base de datos que luego se revierte puede dejar un job sobre datos inexistentes. Se mitiga encolando después del `COMMIT` o con colas en la propia base de datos (patrón *outbox*).
- **Ciclo de vida**: pendiente → en proceso → completado o fallido (con reintentos y *backoff*).
