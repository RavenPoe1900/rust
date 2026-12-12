# 39 · Base de datos con sqlx

> Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p db-sqlx` · Tests: `cargo test -p db-sqlx`

<!-- nav -->
[← 38 · API REST con Axum](../38-api-axum/README.md) · [Índice](../../README.md#hoja-de-ruta) · [40 · Primer proyecto con Loco →](../../loco/lecciones/40-primer-proyecto.md)
<!-- /nav -->

## Qué vas a aprender

- qué es una **base de datos** y por qué hace falta;
- cómo se organizan los datos en **tablas**, **filas** y **columnas**;
- lo básico de **SQL**: crear tablas, insertar, consultar, actualizar y borrar;
- qué es **SQLite** y por qué no hay que instalar nada;
- **sqlx**: ejecutar SQL desde Rust de forma async;
- el **pool de conexiones**;
- **parámetros** (`?` y `.bind()`) y por qué evitan la **inyección SQL**;
- convertir filas en structs con **`FromRow`**;
- **transacciones**: todo o nada.

Conviene haber leído las lecciones [21](../21-errores/README.md) (`Result`, `?`, `From`), [34](../34-json/README.md) (derive de serde), [37](../37-async-tokio/README.md) (async) y [38](../38-api-axum/README.md) (estado compartido).

---

## Conceptos desde cero

### 1. Por qué una base de datos

En la lección 38, los gatos se guardaban en un `BTreeMap` dentro del programa. Problemas:

- **Al parar el servidor, se pierde todo**: la memoria se libera.
- **No escala**: si arrancas dos copias del servidor, cada una tiene sus propios gatos.
- **Buscar es manual**: para "los gatos de menos de 5 años, ordenados por nombre", hay que escribir el código cada vez.

Una **base de datos** es un programa especializado en **guardar datos de forma permanente** y **buscarlos rápido**. Tu servidor le envía órdenes ("guarda esto", "dame aquello") y ella se ocupa de guardarlo en disco, de que no se corrompa y de encontrarlo deprisa.

### 2. Tablas, filas y columnas

Las bases de datos **relacionales** (las más comunes) guardan los datos en **tablas**, parecidas a una hoja de cálculo:

```text
tabla: usuarios
┌────┬────────┬───────────────┐
│ id │ nombre │ email         │   ← columnas: qué datos tiene cada registro
├────┼────────┼───────────────┤
│ 1  │ Ana    │ ana@mail.com  │   ← una fila: un registro
│ 2  │ Luis   │ luis@mail.com │
└────┴────────┴───────────────┘
```

- Una **tabla** agrupa registros del mismo tipo (usuarios, productos, pedidos).
- Cada **columna** tiene un nombre y un tipo (número, texto...).
- Cada **fila** es un registro.
- La **clave primaria** (aquí `id`) es la columna que identifica cada fila sin repetirse.

Es casi lo mismo que un `Vec` de structs: la tabla es el `Vec`, cada fila un struct y cada columna un campo.

### 3. SQL: el idioma de las bases de datos

**SQL** (*Structured Query Language*) es el lenguaje para dar órdenes a una base de datos relacional. Cinco órdenes cubren casi todo:

```sql
-- crear una tabla
CREATE TABLE usuarios (
    id     INTEGER PRIMARY KEY AUTOINCREMENT,
    nombre TEXT NOT NULL,
    email  TEXT NOT NULL UNIQUE
);

-- insertar una fila (Crear)
INSERT INTO usuarios (nombre, email) VALUES ('Ana', 'ana@mail.com');

-- consultar (Leer)
SELECT id, nombre FROM usuarios WHERE id = 1;

-- cambiar (Actualizar)
UPDATE usuarios SET nombre = 'Ana María' WHERE id = 1;

-- borrar (Borrar)
DELETE FROM usuarios WHERE id = 2;
```

Son las cuatro operaciones **CRUD** de la lección 38, ahora sobre la base de datos.

**Restricciones** en `CREATE TABLE`: reglas que la propia base de datos hace cumplir, aunque el programa tenga un bug:

| Restricción | Significa |
|---|---|
| `PRIMARY KEY` | identifica la fila; no se repite |
| `AUTOINCREMENT` | la base de datos asigna 1, 2, 3... sola |
| `NOT NULL` | la columna es obligatoria |
| `UNIQUE` | no puede haber dos filas con el mismo valor (dos usuarios con el mismo email) |
| `CHECK (precio >= 0)` | una condición que debe cumplirse siempre |
| `DEFAULT 0` | valor si no se indica |

### 4. SQLite y sqlx

Hay muchas bases de datos: PostgreSQL, MySQL, SQLite... Casi todas son **servidores aparte** que hay que instalar y arrancar. **SQLite** es distinta: es una librería que guarda toda la base de datos **en un archivo** (o en memoria), sin servidor. Es perfecta para aprender y para aplicaciones pequeñas.

En esta lección se usa `sqlite::memory:`: una base de datos **en memoria**, que se crea al arrancar y desaparece al terminar. No hay que instalar nada.

**sqlx** es el crate para hablar con bases de datos desde Rust: envía tu SQL, recibe los resultados y los convierte a tipos de Rust. Es async (lección 37), así que las consultas no bloquean el servidor mientras esperan.

```toml
[dependencies]
sqlx = { version = "0.9", features = ["runtime-tokio", "sqlite"] }
tokio = { version = "1", features = ["full"] }
```

Las *features* eligen el runtime (Tokio) y la base de datos (SQLite). Para PostgreSQL sería `"postgres"`.

### 5. Conectarse: el pool de conexiones

Para hablar con la base de datos hace falta una **conexión**. Abrir una cuesta tiempo, así que no se abre una por consulta. Se usa un **pool de conexiones**: un grupo de conexiones abiertas que se **prestan** a quien las necesita y se **devuelven** al terminar.

**Analogía:** los carritos de un supermercado. No se fabrica un carrito para cada cliente: hay unos cuantos en la entrada, coges uno, lo usas y lo devuelves.

```rust
use sqlx::sqlite::SqlitePoolOptions;

let pool = SqlitePoolOptions::new()
    .max_connections(1)
    .connect("sqlite::memory:")
    .await?;
```

- `connect("...")` recibe la **dirección** de la base de datos. Para un archivo sería `"sqlite://datos.db"`; para PostgreSQL, `"postgres://usuario:clave@servidor/nombre"`.
- `max_connections(1)`: con `sqlite::memory:`, **cada conexión tiene su propia base de datos en memoria**. Con varias, una crearía la tabla y otra no la vería. Con una base de datos real (un archivo o PostgreSQL) se usan varias.

El pool es barato de clonar (lleva un `Arc` dentro, lección 35), así que se comparte entre todos los handlers como estado (lección 38).

### 6. Ejecutar SQL: `query`, `bind` y `execute`

```rust
sqlx::query(
    "CREATE TABLE usuarios (
        id     INTEGER PRIMARY KEY AUTOINCREMENT,
        nombre TEXT NOT NULL,
        email  TEXT NOT NULL UNIQUE
    )",
)
.execute(&pool)
.await?;

let r = sqlx::query("INSERT INTO usuarios (nombre, email) VALUES (?, ?)")
    .bind("Ana")
    .bind("ana@mail.com")
    .execute(&pool)
    .await?;
println!("insertado con id {}", r.last_insert_rowid());
```

```text
insertado con id 1
```

- **`sqlx::query("SQL")`** prepara una orden.
- Los **`?`** del SQL son **huecos** para valores. Cada **`.bind(valor)`** rellena el siguiente hueco, en orden.
- **`.execute(&pool)`** la envía usando una conexión del pool. Para órdenes que no devuelven filas (`CREATE`, `INSERT`, `UPDATE`, `DELETE`).
- Es async: lleva **`.await`**. Y puede fallar: devuelve un `Result`, de ahí el **`?`**.
- `last_insert_rowid()` da el `id` que la base de datos asignó a la fila nueva.

Para saber cuántas filas cambió un `UPDATE` o un `DELETE`, `rows_affected()`:

```rust
let r = sqlx::query("UPDATE usuarios SET nombre = ? WHERE id = ?").bind("Ana María").bind(1).execute(&pool).await?;
println!("filas cambiadas: {}", r.rows_affected());

let r = sqlx::query("DELETE FROM usuarios WHERE id = ?").bind(2).execute(&pool).await?;
println!("filas borradas: {}", r.rows_affected());
```

```text
filas cambiadas: 1
filas borradas: 1
```

Si el `id` no existiera, `rows_affected()` sería 0: así se sabe si había algo que cambiar.

### 7. Inyección SQL: por qué siempre `?` y `.bind()`

Parece más fácil meter los valores directamente en el texto del SQL con `format!`:

```rust
let sql = format!("SELECT * FROM usuarios WHERE email = '{entrada}'");   // ❌ peligroso
```

Funciona con un email normal. Pero si un usuario malicioso escribe en el formulario esto:

```text
x' OR '1'='1
```

el SQL que se ejecuta es:

```sql
SELECT * FROM usuarios WHERE email = 'x' OR '1'='1'
```

`'1'='1'` siempre es verdad, así que la consulta devuelve **todos los usuarios**. El texto del usuario ha **cambiado el significado** de tu SQL. Eso es la **inyección SQL**, uno de los ataques más comunes y graves: con ella se roban bases de datos enteras o se borran tablas.

**Con `?` y `.bind()` es imposible**, porque el SQL y los valores viajan **por separado** a la base de datos. El valor nunca se interpreta como SQL, solo como un dato:

```rust
let seguro: Vec<Usuario> = sqlx::query_as("SELECT * FROM usuarios WHERE email = ?")
    .bind(entrada)
    .fetch_all(&pool)
    .await?;
```

```text
SELECT * FROM usuarios WHERE email = 'x' OR '1'='1'
concatenando: 1 usuarios
con bind: 0 usuarios
```

(Con `format!` devolvió todos los usuarios que había en la tabla; con `.bind()`, ninguno, porque nadie tiene ese email.)

**sqlx te protege al compilar.** En sqlx 0.9, pasar un `String` construido con `format!` ni siquiera compila:

```text
error[E0277]: dynamic SQL strings should be audited for possible injections
   --> src/main.rs:78:48
    |
 78 |     let peligro: Vec<Usuario> = sqlx::query_as(&sql).fetch_all(&pool).await?;
    |                                 -------------- ^^^^ dynamic SQL string
    |
    = help: the trait `SqlSafeStr` is not implemented for `&std::string::String`
    = note: prefer literal SQL strings with bind parameters or `QueryBuilder` to add dynamic data to a query.
```

Solo acepta SQL escrito literalmente entre comillas en el código. Si de verdad necesitas construirlo (y has comprobado que es seguro), hay que envolverlo en `sqlx::AssertSqlSafe(...)`, que deja claro en el código que es una excepción revisada. **Regla: los datos del usuario, siempre con `.bind()`.**

### 8. Leer filas

Para consultas que **devuelven filas** (`SELECT`), en vez de `execute` se usa uno de estos:

| Método | Devuelve | Cuándo |
|---|---|---|
| `fetch_all` | `Vec` con todas las filas | listas |
| `fetch_one` | una fila; **error** si no hay ninguna | cuando seguro que existe (un `COUNT`) |
| `fetch_optional` | `Option`: `Some(fila)` o `None` | buscar por id, que puede no existir |

**Leer columna a columna** con `Row::get`:

```rust
use sqlx::Row;

let filas = sqlx::query("SELECT id, nombre FROM usuarios").fetch_all(&pool).await?;
for fila in &filas {
    let id: i64 = fila.get("id");
    let nombre: String = fila.get("nombre");
    println!("{id}: {nombre}");
}
```

```text
1: Ana
2: Luis
```

Funciona, pero es pesado. Lo normal es convertir cada fila en un struct.

### 9. Filas a structs: `FromRow` y `query_as`

Con **`#[derive(FromRow)]`**, sqlx genera el código que lee cada columna y la mete en el campo del mismo nombre (como hace serde con el JSON, lección 34):

```rust
use sqlx::FromRow;

#[derive(Debug, FromRow)]
struct Usuario {
    id: i64,
    nombre: String,
    email: String,
}

let todos: Vec<Usuario> = sqlx::query_as("SELECT * FROM usuarios").fetch_all(&pool).await?;
println!("{:?}", todos);

let uno: Option<Usuario> = sqlx::query_as("SELECT * FROM usuarios WHERE id = ?").bind(1).fetch_optional(&pool).await?;
println!("{:?}", uno);

let ninguno: Option<Usuario> = sqlx::query_as("SELECT * FROM usuarios WHERE id = ?").bind(99).fetch_optional(&pool).await?;
println!("{:?}", ninguno);
```

```text
[Usuario { id: 1, nombre: "Ana", email: "ana@mail.com" }, Usuario { id: 2, nombre: "Luis", email: "luis@mail.com" }]
Some(Usuario { id: 1, nombre: "Ana", email: "ana@mail.com" })
None
```

- **`query_as`** es como `query`, pero convierte cada fila en el tipo que pides (`Usuario`).
- El tipo se indica en la variable (`Vec<Usuario>`, `Option<Usuario>`), igual que con `collect` o `from_str`.

Los tipos de columna se corresponden así:

| SQLite | Rust |
|---|---|
| `INTEGER` | `i64` |
| `REAL` | `f64` |
| `TEXT` | `String` |
| columna que puede ser `NULL` | `Option<...>` |

### 10. Errores de la base de datos

Las consultas devuelven `Result<..., sqlx::Error>`. Algunos errores típicos:

```text
error returned from database: (code: 2067) UNIQUE constraint failed: usuarios.email
error returned from database: (code: 1299) NOT NULL constraint failed: usuarios.email
error returned from database: (code: 1) no such table: clientes
no column found for name: edad
```

| Error | Causa |
|---|---|
| `UNIQUE constraint failed` | insertar un valor repetido en una columna `UNIQUE` (un email ya registrado) |
| `NOT NULL constraint failed` | no dar valor a una columna obligatoria |
| `no such table` | la tabla no existe (nombre mal escrito, o no se creó) |
| `no column found for name` | el struct de `FromRow` tiene un campo que la consulta no devuelve |

Fíjate en que **las restricciones de la tabla te protegen**: aunque el código olvide comprobar si un email ya existe, la base de datos no deja guardar el duplicado. En una API, lo normal es convertir estos errores en una respuesta clara (un 409 o un 422) en vez de un 500. El código de la lección detecta el duplicado con `is_unique_violation()`.

### 11. Transacciones: todo o nada

Muchas operaciones son **varias órdenes que deben ir juntas**. Al vender un producto: comprobar el stock, restarlo, crear el pedido... Si falla a mitad, no quieres quedarte con el stock restado y sin pedido.

Una **transacción** agrupa varias órdenes para que se apliquen **todas o ninguna**:

- `pool.begin()` empieza la transacción.
- Las órdenes se ejecutan con `&mut *tx` en vez de `&pool`.
- **`tx.commit()`** confirma: todos los cambios se guardan a la vez.
- Si la transacción se descarta **sin `commit`** (por un `return`, un `?` con error o el final del bloque), se hace **ROLLBACK**: todos sus cambios se deshacen.

```rust
{
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE usuarios SET nombre = 'CAMBIADO'").execute(&mut *tx).await?;
    // sin commit
}   // ← tx se descarta: ROLLBACK
let n: (String,) = sqlx::query_as("SELECT nombre FROM usuarios WHERE id = 1").fetch_one(&pool).await?;
println!("tras rollback: {}", n.0);

let mut tx = pool.begin().await?;
sqlx::query("UPDATE usuarios SET nombre = 'Ana' WHERE id = 1").execute(&mut *tx).await?;
tx.commit().await?;
let n: (String,) = sqlx::query_as("SELECT nombre FROM usuarios WHERE id = 1").fetch_one(&pool).await?;
println!("tras commit: {}", n.0);
```

```text
tras rollback: Ana María
tras commit: Ana
```

**Analogía:** una transferencia bancaria. Sacar dinero de una cuenta y meterlo en otra son dos pasos, pero el banco los trata como uno: o pasan los dos o ninguno. Nunca desaparece dinero a medio camino.

El rollback automático es el `Drop` de la lección 35: la transacción es dueña de los cambios y, si muere sin confirmarlos, los deshace. No hay forma de olvidarse.

(`(String,)` es una **tupla de un elemento**: `query_as` también puede convertir una fila en una tupla, útil para consultas de una o dos columnas.)

### 12. ¿Y los ORM?

Un **ORM** (*Object-Relational Mapping*) es una librería que genera el SQL por ti a partir de structs: en vez de escribir `SELECT * FROM usuarios WHERE id = ?`, escribes algo como `Usuario::find_by_id(1)`.

**sqlx no es un ORM**: tú escribes el SQL, y sqlx lo ejecuta y convierte los resultados. Es más explícito y se ve exactamente qué se envía a la base de datos.

**Loco usa SeaORM**, un ORM construido sobre sqlx. Lo verás en la [lección 41](../../loco/lecciones/41-modelos-migraciones.md). Saber SQL y sqlx te ayudará a entender qué hace SeaORM por debajo.

---

## Qué hay en el código

[src/main.rs](src/main.rs) gestiona una tabla de productos. Ejecútalo con `cargo run -p db-sqlx`:

```text
── básico ──
  total de productos: 2
── intermedio ──
  con stock: [Producto { id: 1, nombre: "teclado", precio: 5000, stock: 10 }]
  id 2: Some(Producto { id: 2, nombre: "mouse", precio: 2000, stock: 0 })
  id 99: None
  ¿actualizado? true
── avanzado ──
  vender 3 teclados → Ok(7)
  vender 1 mouse    → Err(SinStock { disponible: 0 })
  vender id 99      → Err(NoExiste)
  duplicado: ¿unique? true
```

| Nivel | Dónde | Qué verás |
|---|---|---|
| 🟢 Básico | `conectar`, `crear_tablas`, `insertar`, `basico()` | Pool, `CREATE TABLE` con restricciones, `INSERT` con `.bind()`, `Row::get` (secciones 5–8) |
| 🟡 Intermedio | `Producto`, `listar_con_stock`, `buscar`, `cambiar_precio` | `FromRow`, `query_as`, `fetch_all`, `fetch_optional`, `rows_affected` (secciones 8–9) |
| 🔴 Avanzado | `ErrorVenta`, `vender`, `es_violacion_unique` | Transacción con rollback automático, errores de la BD convertidos en error propio (secciones 10–11) |

**Del código, lo que no se ha explicado arriba:**
- Los precios se guardan en **céntimos** como enteros (`5000` = 50,00): con `f64` aparecen errores de redondeo, y con dinero no se puede.
- `SELECT COUNT(*) AS total FROM productos`: `COUNT(*)` cuenta filas y `AS total` le da nombre a la columna del resultado.
- `ORDER BY nombre` ordena el resultado; `WHERE stock > 0` filtra.
- `query_as::<_, Producto>(...)`: el *turbofish* con `_` deja que Rust deduzca el primer tipo y fija el segundo.
- En `vender`, `impl From<sqlx::Error> for ErrorVenta` permite usar `?` con errores de sqlx dentro de una función que devuelve `ErrorVenta` (lección 21).
- `let (stock,) = fila.ok_or(ErrorVenta::NoExiste)?;` desempaqueta la tupla de un elemento, o devuelve `NoExiste` si no había fila.
- `matches!(e, sqlx::Error::Database(db) if db.is_unique_violation())` comprueba si el error es de la base de datos **y** es por un `UNIQUE`.
- `&mut *tx`: la transacción contiene una conexión; `&mut *tx` presta esa conexión para usarla en una consulta.

## Si vienes de NestJS / TypeORM

| NestJS / TypeORM | sqlx |
|---|---|
| `TypeOrmModule.forRoot({...})` | `SqlitePoolOptions::new().connect(...)` |
| `repo.find()` | `query_as("SELECT ...").fetch_all(&pool)` |
| `repo.findOne({ where: { id } })` | `query_as("... WHERE id = ?").bind(id).fetch_optional(&pool)` |
| `repo.save(entidad)` | `query("INSERT ...").bind(...).execute(&pool)` |
| `@Entity()` class | `#[derive(FromRow)] struct` |
| `queryRunner.startTransaction()` / `commitTransaction()` | `pool.begin()` / `tx.commit()` |
| `rollbackTransaction()` (a mano) | automático si no hay `commit` |
| ORM que genera el SQL | SQL escrito a mano (el ORM de Loco es SeaORM) |

## Errores comunes

| Error | Causa | Solución |
|---|---|---|
| `dynamic SQL strings should be audited for possible injections` | Pasar un `String` construido con `format!` | Escribir el SQL literal y los valores con `.bind()` |
| `no such table` con `sqlite::memory:` | Varias conexiones: cada una tiene su propia base de datos | `max_connections(1)` (o usar un archivo) |
| `no column found for name` | Un campo del struct no está en el `SELECT` | Añadir la columna al `SELECT`, o quitar el campo |
| `UNIQUE constraint failed` | Valor repetido en una columna `UNIQUE` | Comprobarlo antes, o tratar el error (`is_unique_violation`) |
| `no rows returned by a query that expected to return at least one row` | `fetch_one` sin resultados | `fetch_optional` |
| `type annotations needed` en `query_as` | No se sabe en qué struct convertir | `let x: Vec<Producto> = ...` |
| Los cambios de una transacción desaparecen | Falta `tx.commit().await?` | Hacer `commit` al final |

## Cómo funciona Rust por dentro

**El pool es un `Arc` por dentro.** Clonarlo solo suma 1 a un contador (lección 35). Cada consulta pide una conexión libre, la usa y la devuelve; si no hay ninguna libre, espera (async, sin bloquear el hilo).

**Los parámetros viajan aparte.** Con `?` y `.bind()`, sqlx envía a la base de datos el texto del SQL y, por separado, la lista de valores. La base de datos compila el SQL **antes** de ver los valores, así que un valor nunca puede cambiar la estructura de la consulta.

**`FromRow` se genera al compilar.** El `derive` escribe el código que lee cada columna por nombre y la convierte al tipo del campo. Si la columna no existe o el tipo no encaja, da un error **al ejecutar** la consulta. sqlx también tiene `query!` y `query_as!` (con `!`), macros que se conectan a la base de datos **mientras compilas** y comprueban que el SQL es correcto y que los tipos encajan; necesitan una variable de entorno `DATABASE_URL` con la dirección de la base de datos.

**Rollback con `Drop`.** `Transaction` implementa `Drop`: si se destruye sin que se haya llamado a `commit()`, deshace los cambios. Es el mismo principio que libera la memoria al salir de un bloque (lección 16), aplicado a la base de datos.

## Resumen

- Una **base de datos** guarda datos de forma permanente y los busca rápido. Las relacionales usan **tablas** (filas = registros, columnas = campos).
- **SQL**: `CREATE TABLE`, `INSERT`, `SELECT`, `UPDATE`, `DELETE`. Las **restricciones** (`NOT NULL`, `UNIQUE`, `CHECK`) las hace cumplir la propia base de datos.
- **SQLite** guarda todo en un archivo o en memoria, sin servidor. **sqlx** la usa desde Rust, de forma async.
- **Pool de conexiones**: conexiones abiertas que se prestan y devuelven; se comparte como estado.
- **Siempre `?` + `.bind()`** para los valores: evita la **inyección SQL**. sqlx rechaza el SQL construido con `format!`.
- `execute` para órdenes; `fetch_all`, `fetch_one` y `fetch_optional` para leer.
- **`#[derive(FromRow)]`** + **`query_as`** convierten filas en structs.
- **Transacciones**: `begin` … `commit`; sin `commit`, todo se deshace solo.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Base de datos](../../glosario/39-db-sqlx/base-de-datos.md) · [SQL](../../glosario/39-db-sqlx/sql.md) · [SQLite](../../glosario/39-db-sqlx/sqlite.md) · [Pool de conexiones](../../glosario/39-db-sqlx/pool-de-conexiones.md) · [Consulta parametrizada](../../glosario/39-db-sqlx/consulta-parametrizada.md) · [Inyección SQL](../../glosario/39-db-sqlx/inyeccion-sql.md) · [Migración](../../glosario/39-db-sqlx/migracion.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 38 · API REST con Axum](../38-api-axum/README.md) · [Índice](../../README.md#hoja-de-ruta) · [40 · Primer proyecto con Loco →](../../loco/lecciones/40-primer-proyecto.md)
<!-- /nav -->
