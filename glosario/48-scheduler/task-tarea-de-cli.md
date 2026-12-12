# Task (tarea de CLI)

> Lección [48 · Scheduler (tareas programadas)](../../loco/lecciones/48-scheduler.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **task** es un **comando de terminal que vive dentro de tu aplicación**, para trabajos de mantenimiento (borrar datos de prueba, crear un administrador...). Tiene acceso a la misma base de datos y configuración que el servidor. Se escribe implementando el trait `Task` (`task()` y `run()`), se registra en `register_tasks` y se ejecuta con `cargo loco task nombre clave:valor`. El scheduler puede lanzarlas a una hora fija.

## Ejemplos

```rust
#[async_trait]
impl Task for LimpiarMascotas {
    fn task(&self) -> TaskInfo {
        TaskInfo { name: "limpiar_mascotas".into(), detail: "Borra mascotas de una especie".into() }
    }
    async fn run(&self, ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        let especie = vars.cli_arg("especie")?;
        // borrar de ctx.db...
        Ok(())
    }
}
```

```bash
cargo loco task limpiar_mascotas especie:pez
```

## Para profundizar

Una *task* es un comando de administración propio de la aplicación, que se ejecuta bajo demanda con `cargo loco task <nombre> [clave:valor...]` (o con el binario `-cli` en producción). Tiene acceso completo al `AppContext`.

- **Implementación**: un struct que implementa el trait `Task` con `task()` (nombre y descripción, que aparecen en `cargo loco task`) y `async fn run(&self, ctx, vars)`. Se registra en `Hooks::register_tasks`.
- **Argumentos**: `vars.cli_arg("clave")` lee los parámetros `clave:valor`.
- **Usos**: migraciones de datos puntuales, importaciones y exportaciones, recálculos, limpiezas, creación de usuarios administradores.
- **Con el scheduler**: un job del scheduler puede invocar una task, combinando la lógica reutilizable con la ejecución periódica.
- **Buenas prácticas**: tasks idempotentes, con un modo de prueba (`dry_run:true`) y con registro del progreso, porque se ejecutan contra datos reales.
