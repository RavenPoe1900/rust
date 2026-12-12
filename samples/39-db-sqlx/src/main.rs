//! Lección 39 · Base de datos con sqlx
//!
//! sqlx = SQL escrito a mano, async, sin ORM. Usamos SQLite en memoria:
//! no hace falta instalar nada. (Loco usa SeaORM, que está construido sobre sqlx.)
//!
//! Aquí usamos `sqlx::query(...)` (verificado en ejecución). sqlx también tiene
//! `sqlx::query!(...)`, que verifica el SQL contra la BD EN COMPILACIÓN, pero
//! necesita una variable DATABASE_URL al compilar.

use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};
use sqlx::{FromRow, Row};

async fn conectar() -> Result<SqlitePool, sqlx::Error> {
    // ⚠️ Con `sqlite::memory:` cada conexión tiene SU PROPIA base de datos,
    // así que limitamos el pool a 1 conexión.
    SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await
}

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
async fn crear_tablas(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS productos (
            id     INTEGER PRIMARY KEY AUTOINCREMENT,
            nombre TEXT    NOT NULL UNIQUE,
            precio INTEGER NOT NULL CHECK (precio >= 0),
            stock  INTEGER NOT NULL DEFAULT 0
        )",
    )
    .execute(pool)
    .await?;
    Ok(())
}

async fn insertar(pool: &SqlitePool, nombre: &str, precio: i64, stock: i64) -> Result<i64, sqlx::Error> {
    // `?` + `.bind()` = parámetros: NUNCA concatenes strings (inyección SQL).
    let r = sqlx::query("INSERT INTO productos (nombre, precio, stock) VALUES (?, ?, ?)")
        .bind(nombre)
        .bind(precio)
        .bind(stock)
        .execute(pool)
        .await?;
    Ok(r.last_insert_rowid())
}

async fn basico(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    crear_tablas(pool).await?;
    insertar(pool, "teclado", 5000, 10).await?;
    insertar(pool, "mouse", 2000, 0).await?;
    let fila = sqlx::query("SELECT COUNT(*) AS total FROM productos").fetch_one(pool).await?;
    let total: i64 = fila.get("total"); // leer columna por nombre
    println!("  total de productos: {total}");
    Ok(())
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// FromRow: mapea filas a structs (≈ entidad de TypeORM, pero sin magia).
#[derive(Debug, FromRow, PartialEq)]
struct Producto {
    id: i64,
    nombre: String,
    precio: i64,
    stock: i64,
}

async fn listar_con_stock(pool: &SqlitePool) -> Result<Vec<Producto>, sqlx::Error> {
    sqlx::query_as::<_, Producto>("SELECT * FROM productos WHERE stock > 0 ORDER BY nombre").fetch_all(pool).await
}

async fn buscar(pool: &SqlitePool, id: i64) -> Result<Option<Producto>, sqlx::Error> {
    sqlx::query_as("SELECT * FROM productos WHERE id = ?").bind(id).fetch_optional(pool).await // None si no existe
}

async fn cambiar_precio(pool: &SqlitePool, id: i64, precio: i64) -> Result<bool, sqlx::Error> {
    let r = sqlx::query("UPDATE productos SET precio = ? WHERE id = ?").bind(precio).bind(id).execute(pool).await?;
    Ok(r.rows_affected() == 1)
}

async fn intermedio(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    println!("  con stock: {:?}", listar_con_stock(pool).await?);
    println!("  id 2: {:?}", buscar(pool, 2).await?);
    println!("  id 99: {:?}", buscar(pool, 99).await?);
    println!("  ¿actualizado? {}", cambiar_precio(pool, 1, 4500).await?);
    Ok(())
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Transacciones (todo o nada) y errores de la BD como errores de dominio.
#[derive(Debug, PartialEq)]
enum ErrorVenta {
    SinStock { disponible: i64 },
    NoExiste,
    Db(String),
}

impl From<sqlx::Error> for ErrorVenta {
    fn from(e: sqlx::Error) -> Self {
        ErrorVenta::Db(e.to_string())
    }
}

async fn vender(pool: &SqlitePool, id: i64, cantidad: i64) -> Result<i64, ErrorVenta> {
    let mut tx = pool.begin().await?; // BEGIN
    let fila: Option<(i64,)> = sqlx::query_as("SELECT stock FROM productos WHERE id = ?").bind(id).fetch_optional(&mut *tx).await?;
    let (stock,) = fila.ok_or(ErrorVenta::NoExiste)?;
    if stock < cantidad {
        return Err(ErrorVenta::SinStock { disponible: stock }); // `tx` se descarta → ROLLBACK automático
    }
    sqlx::query("UPDATE productos SET stock = stock - ? WHERE id = ?").bind(cantidad).bind(id).execute(&mut *tx).await?;
    tx.commit().await?; // COMMIT
    Ok(stock - cantidad)
}

fn es_violacion_unique(e: &sqlx::Error) -> bool {
    matches!(e, sqlx::Error::Database(db) if db.is_unique_violation())
}

async fn avanzado(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    println!("  vender 3 teclados → {:?}", vender(pool, 1, 3).await);
    println!("  vender 1 mouse    → {:?}", vender(pool, 2, 1).await);
    println!("  vender id 99      → {:?}", vender(pool, 99, 1).await);
    let dup = insertar(pool, "teclado", 1, 1).await;
    println!("  duplicado: ¿unique? {}", dup.as_ref().is_err_and(es_violacion_unique));
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let pool = conectar().await?;
    println!("── básico ──");
    basico(&pool).await?;
    println!("── intermedio ──");
    intermedio(&pool).await?;
    println!("── avanzado ──");
    avanzado(&pool).await
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn bd_con_datos() -> SqlitePool {
        let pool = conectar().await.unwrap();
        crear_tablas(&pool).await.unwrap();
        insertar(&pool, "a", 100, 5).await.unwrap();
        insertar(&pool, "b", 200, 0).await.unwrap();
        pool
    }

    #[tokio::test]
    async fn consultas() {
        let pool = bd_con_datos().await;
        let lista = listar_con_stock(&pool).await.unwrap();
        assert_eq!(lista, vec![Producto { id: 1, nombre: "a".into(), precio: 100, stock: 5 }]);
        assert!(buscar(&pool, 42).await.unwrap().is_none());
        assert!(cambiar_precio(&pool, 2, 150).await.unwrap());
        assert!(!cambiar_precio(&pool, 42, 1).await.unwrap());
    }

    #[tokio::test]
    async fn transaccion_hace_rollback() {
        let pool = bd_con_datos().await;
        assert_eq!(vender(&pool, 1, 2).await, Ok(3));
        assert_eq!(vender(&pool, 1, 10).await, Err(ErrorVenta::SinStock { disponible: 3 }));
        assert_eq!(buscar(&pool, 1).await.unwrap().unwrap().stock, 3); // no cambió
        assert_eq!(vender(&pool, 9, 1).await, Err(ErrorVenta::NoExiste));
    }

    #[tokio::test]
    async fn restricciones_de_la_bd() {
        let pool = bd_con_datos().await;
        let e = insertar(&pool, "a", 1, 1).await.unwrap_err();
        assert!(es_violacion_unique(&e));
        assert!(insertar(&pool, "c", -5, 1).await.is_err()); // CHECK (precio >= 0)
    }
}
