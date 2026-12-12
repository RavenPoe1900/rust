# 49 · Tasks de CLI

> Código de la lección: [tienda/src/tasks/limpiar_mascotas.rs](../tienda/src/tasks/limpiar_mascotas.rs) · `register_tasks` en [tienda/src/app.rs](../tienda/src/app.rs) · test en [tienda/tests/tasks/limpiar_mascotas.rs](../tienda/tests/tasks/limpiar_mascotas.rs)
> Probar: `cargo loco task limpiar_mascotas especie:pez dry:si`

<!-- nav -->
[← 48 · Scheduler (tareas programadas)](48-scheduler.md) · [Índice](../../README.md#hoja-de-ruta) · [50 · Mailers →](50-mailers.md)
<!-- /nav -->

## Qué vas a aprender

- qué es una **task** (tarea de línea de comandos) y para qué sirve;
- cómo se crea: el trait **`Task`** con `task()` y `run()`;
- cómo recibe **argumentos** `clave:valor` y qué pasa si falta uno;
- el patrón **"dry run"**: simular antes de borrar;
- cómo se **registra**, se **lista** y se **ejecuta** (`cargo loco task`);
- cómo se **prueba** con `run_task`.

Usa lo visto en las lecciones [33](../../samples/33-cli/README.md) (programas de línea de comandos), [25](../../samples/25-traits/README.md) (traits) y [41](41-modelos-migraciones.md) (consultas).

---

## Conceptos desde cero

### 1. ¿Qué es una task?

No todo lo que hace una aplicación llega por HTTP. Hay trabajos de **mantenimiento** que lanza una persona (o un programa) desde la terminal:

- borrar datos antiguos o de prueba;
- crear un usuario administrador;
- recalcular estadísticas;
- importar un archivo CSV.

Hacerlos con una ruta de la API sería peligroso (cualquiera podría llamarla) y escribir SQL a mano en la base de datos de producción, arriesgado. Una **task** es un **comando de terminal que vive dentro de tu aplicación**: tiene acceso a la misma base de datos, configuración y modelos que el servidor, pero solo lo puede ejecutar quien tenga acceso a la máquina.

**Analogía:** las herramientas del cuarto de mantenimiento de un edificio. Los vecinos (clientes de la API) no las ven; el conserje (tú, en la terminal) las usa cuando hace falta.

| | Handler (lección 38) | Worker (lección 47) | Task |
|---|---|---|---|
| Lo inicia | una petición HTTP | `perform_later` desde el código | una persona o el scheduler, desde la terminal |
| Responde a | un cliente | nadie (segundo plano) | la terminal (`println!`) |
| Ejemplo | `GET /api/productos` | enviar un email | borrar mascotas de prueba |

### 2. Una task en Loco

Se genera con `cargo loco generate task limpiar_mascotas`. [`src/tasks/limpiar_mascotas.rs`](../tienda/src/tasks/limpiar_mascotas.rs):

```rust
pub struct LimpiarMascotas;

#[async_trait]
impl Task for LimpiarMascotas {
    // 1. nombre y descripción (lo que sale al listar las tasks)
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "limpiar_mascotas".to_string(),
            detail: "Borra las mascotas de una especie: especie:<nombre> [dry:si]".to_string(),
        }
    }

    // 2. lo que hace
    async fn run(&self, ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        let especie = vars.cli_arg("especie")?;
        let filtro = Entity::find().filter(Column::Especie.eq(especie));
        if vars.cli_arg("dry").is_ok() {
            println!("se borrarían {} mascota(s) de especie '{especie}'", filtro.count(&ctx.db).await?);
            return Ok(());
        }
        let r = Entity::delete_many().filter(Column::Especie.eq(especie)).exec(&ctx.db).await?;
        println!("borradas {} mascota(s) de especie '{especie}'", r.rows_affected);
        Ok(())
    }
}
```

- `pub struct LimpiarMascotas;` es un struct **sin campos**: solo sirve para implementar el trait.
- **`task()`** devuelve el nombre con el que se invoca y una ayuda.
- **`run()`** recibe el **`AppContext`** (la base de datos en `ctx.db`) y los argumentos (`vars`).
- `delete_many().filter(...).exec(...)` borra **todas** las filas que cumplan el filtro (lección 41 tenía `delete_by_id`, que borra una).
- Los mensajes para quien ejecuta la task se escriben con `println!`.

### 3. Argumentos `clave:valor`

Los argumentos se escriben después del nombre, como `clave:valor`:

```bash
cargo loco task limpiar_mascotas especie:pez dry:si
#                                └ clave especie = "pez"
#                                             └ clave dry = "si"
```

Dentro de `run`, **`vars.cli_arg("especie")`** devuelve `Result`: `Ok(valor)` si vino, `Err` si no.

- Con **`?`**, un argumento obligatorio que falta termina la task con un error claro:

  ```text
  $ cargo loco task limpiar_mascotas
  Error: Message("the argument especie does not exist")
  ```

- Con **`.is_ok()`**, se usa como **interruptor**: solo importa si vino o no (`dry:si`, `dry:no` o `dry:loquesea` activan el modo simulación).

Los valores siempre llegan como **texto**. Si necesitas un número: `vars.cli_arg("dias")?.parse::<u32>()` (lección 9).

### 4. "Dry run": simular antes de hacer

Una task que **borra** datos es peligrosa: un error en el filtro y pierdes datos de producción. El patrón **dry run** ("ensayo en seco") consiste en una opción que **muestra lo que se haría sin hacerlo**:

```text
$ cargo loco task limpiar_mascotas especie:pez dry:si
se borrarían 1 mascota(s) de especie 'pez'

$ cargo loco task limpiar_mascotas especie:pez
borradas 1 mascota(s) de especie 'pez'

$ cargo loco task limpiar_mascotas especie:pez
borradas 0 mascota(s) de especie 'pez'
```

La tercera vez no queda ninguna: ejecutarla de nuevo no rompe nada (es **idempotente**, lección 47).

### 5. Registrar, listar y ejecutar

Igual que los workers, las tasks se **registran** en [`app.rs`](../tienda/src/app.rs):

```rust
fn register_tasks(tasks: &mut Tasks) {
    tasks.register(tasks::limpiar_mascotas::LimpiarMascotas);
    // tasks-inject (do not remove)
    tasks.register(tasks::user_create::UserCreate);
    tasks.register(tasks::user_delete::UserDelete);
}
```

`cargo loco task` sin nombre **lista** todas, con su ayuda:

```text
$ cargo loco task
limpiar_mascotas              [Borra las mascotas de una especie: especie:<nombre> [dry:si]]
user:create                   [Create a new user with email, name, and password. ...
Usage:
cargo run task user:create email:user@example.com name:"John Doe" password:"securepassword"]
user:delete                   [Delete a user by pid. Prompts for confirmation unless force:true is given. ...]
```

Un nombre que no existe:

```text
$ cargo loco task no_existe
Error: TaskNotFound("no_existe")
```

`user:create` y `user:delete` vienen con Loco: sirven para crear o borrar usuarios desde la terminal (por ejemplo, el primer administrador). `// tasks-inject (do not remove)` es la marca donde el generador añade las tasks nuevas.

### 6. Probar una task

[`tests/tasks/limpiar_mascotas.rs`](../tienda/tests/tasks/limpiar_mascotas.rs) usa **`run_task`**, el mismo camino que `cargo loco task`:

```rust
#[tokio::test]
#[serial]
async fn borra_solo_la_especie_indicada() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    crear(ctx, "Nemo", "pez").await;
    crear(ctx, "Michi", "gato").await;

    let vars = |v: Vec<(&str, &str)>| task::Vars::from_cli_args(
        v.into_iter().map(|(k, v)| (k.into(), v.into())).collect());
    let nombre = Some("limpiar_mascotas".to_string());

    // dry run: no borra nada
    run_task::<App>(ctx, nombre.as_ref(), &vars(vec![("especie", "pez"), ("dry", "si")])).await.unwrap();
    assert_eq!(mascotas::Entity::find().count(&ctx.db).await.unwrap(), 2);

    // de verdad: borra solo el pez
    run_task::<App>(ctx, nombre.as_ref(), &vars(vec![("especie", "pez")])).await.unwrap();
    assert_eq!(mascotas::Entity::find().count(&ctx.db).await.unwrap(), 1);

    // sin el argumento obligatorio → error
    assert!(run_task::<App>(ctx, nombre.as_ref(), &task::Vars::default()).await.is_err());
}
```

Comprueba los tres comportamientos: el dry run **no** borra, la ejecución real borra **solo** lo indicado (el gato sigue), y sin argumento da **error**.

---

## Qué hay en el código

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | `cargo loco task` y `cargo loco task limpiar_mascotas especie:pez dry:si` | Listar y ejecutar (secciones 4 y 5) |
| 🟡 Intermedio | Leer [limpiar_mascotas.rs](../tienda/src/tasks/limpiar_mascotas.rs); ejecutarla sin `especie` | `task()`, `run()`, `cli_arg` y el error (secciones 2 y 3) |
| 🔴 Avanzado | Leer el test y [user_create.rs](../tienda/src/tasks/user_create.rs); escribir una task propia (por ejemplo, contar productos sin stock) | `run_task` y una task real de Loco (sección 6) |

**Del código, lo que no se ha explicado arriba:**
- `#[async_trait]` permite `async fn run` dentro del trait (igual que en los workers).
- En el test, `vars` es un **closure** (lección 29) que convierte una lista de pares en `task::Vars`, para no repetir esa conversión tres veces.

## Si vienes de NestJS

| NestJS | Loco |
|---|---|
| `nest-commander` (`@Command`) o un script con `NestFactory.createApplicationContext` | `impl Task` + `cargo loco task` |
| `@Option({ flags: '--especie <x>' })` | `especie:pez` + `vars.cli_arg("especie")?` |
| `npm run script` | `cargo loco task nombre clave:valor` |
| `rake` (Rails) | lo mismo: Loco se inspira en Rails |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| `TaskNotFound("x")` | No está registrada, o el nombre no coincide con `TaskInfo.name` | `tasks.register(...)` en `register_tasks`; revisar el nombre |
| `the argument especie does not exist` | Falta un argumento obligatorio | Pasarlo como `especie:valor` |
| Se borró más de lo previsto | Filtro equivocado | Usar siempre un modo `dry` primero |
| `especie=pez` o `--especie pez` no funciona | El formato es `clave:valor` | `especie:pez` |
| Un número llega como texto | Todos los argumentos son `String` | `.parse::<T>()` |

## Cómo funciona por dentro

**Tasks como trait objects.** `tasks.register(LimpiarMascotas)` guarda la task como `Box<dyn Task>` en una lista (lección 35). Al ejecutar `cargo loco task limpiar_mascotas`, Loco recorre la lista, busca la que tiene ese `name` en su `TaskInfo` y llama a su `run`. Por eso todas pueden convivir en la misma lista aunque sean structs distintos: comparten el trait.

**El mismo arranque que el servidor.** Antes de llamar a `run`, Loco arranca la app (configuración, conexión a la base de datos, `after_context`...) igual que `cargo loco start`, pero sin levantar el servidor web. Por eso la task tiene el mismo `AppContext` y los mismos modelos.

**Un programa aparte cada vez.** Cada `cargo loco task` es un proceso nuevo que arranca, hace su trabajo y termina. Eso es lo que permite al **scheduler** (lección 48) ejecutar tasks a una hora fija: lanza ese mismo comando como subproceso.

## Resumen

- Una **task** es un comando de terminal dentro de tu app, con acceso a su base de datos y configuración. Para mantenimiento, no para clientes.
- `impl Task`: **`task()`** (nombre y ayuda) + **`run(ctx, vars)`** (el trabajo).
- Argumentos **`clave:valor`**; `vars.cli_arg("x")?` para obligatorios, `.is_ok()` para interruptores. Siempre texto.
- Las tasks que borran o modifican datos deben tener un modo **dry run**.
- Se registran en **`register_tasks`**; `cargo loco task` las lista; `cargo loco task nombre clave:valor` ejecuta una.
- Se prueban con **`run_task::<App>(ctx, nombre, vars)`**.

## Glosario de esta lección

Esta lección no tiene carpeta propia en el glosario. El término principal está en la lección 48:

- [Task (tarea de CLI)](../../glosario/48-scheduler/task-tarea-de-cli.md)

---

<!-- nav -->
[← 48 · Scheduler (tareas programadas)](48-scheduler.md) · [Índice](../../README.md#hoja-de-ruta) · [50 · Mailers →](50-mailers.md)
<!-- /nav -->
