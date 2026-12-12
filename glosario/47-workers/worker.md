# Worker

> Lección [47 · Workers y colas](../../loco/lecciones/47-workers.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **worker** es el código (y el proceso) que **ejecuta los trabajos** en segundo plano. En Loco es un struct que implementa `BackgroundWorker<WorkerArgs>`, con el trabajo en su método `perform`, y que se registra en `Hooks::connect_workers`. Analogía: el cocinero que va preparando las comandas que deja el camarero.

## Ejemplos

```rust
pub struct EnviarFactura { pub ctx: AppContext }

#[derive(Deserialize, Serialize)]
pub struct FacturaArgs { pub pedido_id: i32 }

#[async_trait]
impl BackgroundWorker<FacturaArgs> for EnviarFactura {
    fn build(ctx: &AppContext) -> Self { Self { ctx: ctx.clone() } }
    async fn perform(&self, args: FacturaArgs) -> Result<()> {
        // generar el PDF y enviarlo... (puede tardar segundos)
        Ok(())
    }
}
```

## Para profundizar

Un worker es un componente que ejecuta trabajo **asíncrono respecto a la petición HTTP**: el handler encola un job y responde de inmediato, y el worker lo procesa más tarde, en el mismo proceso o en otro. Desacopla la latencia de la respuesta de las tareas lentas o poco fiables (emails, PDFs, llamadas a APIs externas).

- **En Loco**: un struct que implementa `BackgroundWorker<Args>`, con `build(ctx)` y `async fn perform(&self, args)`, registrado en `Hooks::connect_workers`.
- **Garantías**: las colas persistentes ofrecen entrega **al menos una vez**, así que un job puede ejecutarse más de una vez (por reintentos o caídas). `perform` debe ser **idempotente** (comprobar si el trabajo ya se hizo, usar claves de idempotencia).
- **Errores**: devolver `Err` en `perform` permite reintentar. Hay que distinguir los errores transitorios (red) de los permanentes (datos inválidos) para no reintentar indefinidamente.
