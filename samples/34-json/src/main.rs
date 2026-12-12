//! Lección 34 · JSON con serde
//!
//! serde = SERialize + DEserialize. Un `#[derive]` convierte tus structs
//! a/desde JSON (y YAML, TOML, CSV... con otros crates) sin escribir código.
//! ≈ class-transformer de NestJS, pero verificado en compilación.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct Usuario {
    id: u32,
    nombre: String,
    activo: bool,
}

fn basico() -> serde_json::Result<()> {
    let u = Usuario { id: 1, nombre: "Ana".into(), activo: true };

    let texto = serde_json::to_string(&u)?; // struct → JSON
    println!("{texto}");
    println!("{}", serde_json::to_string_pretty(&u)?);

    let de_vuelta: Usuario = serde_json::from_str(&texto)?; // JSON → struct
    println!("{de_vuelta:?}");
    Ok(())
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Atributos para controlar el formato: nombres, opcionales y valores por defecto.
#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")] // nombre_completo ↔ "nombreCompleto"
struct CrearPedidoDto {
    cliente_id: u32,
    productos: Vec<Linea>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cupon: Option<String>, // si falta en el JSON → None; si es None no se escribe
    #[serde(default = "moneda_por_defecto")]
    moneda: String,
    #[serde(rename = "esUrgente", default)]
    urgente: bool,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct Linea {
    sku: String,
    cantidad: u32,
}

fn moneda_por_defecto() -> String {
    "USD".to_string()
}

fn intermedio() {
    let entrada = r#"{
        "clienteId": 7,
        "productos": [{ "sku": "A1", "cantidad": 2 }]
    }"#; // r#"..."# = string "crudo": no hace falta escapar las comillas
    let pedido: CrearPedidoDto = serde_json::from_str(entrada).unwrap();
    println!("{pedido:#?}");
    println!("{}", serde_json::to_string(&pedido).unwrap());

    // Errores de validación con mensajes útiles (línea/columna):
    let mal = r#"{ "clienteId": "siete", "productos": [] }"#;
    match serde_json::from_str::<CrearPedidoDto>(mal) {
        Ok(_) => {}
        Err(e) => println!("error: {e}"),
    }
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Enums etiquetados, JSON dinámico (`Value`), `json!` y `flatten`.

// `tag = "tipo"` → {"tipo": "Tarjeta", "ultimos4": "1234"}  (≈ discriminated union de TS)
#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(tag = "tipo", rename_all = "lowercase")]
enum MetodoPago {
    Efectivo,
    Tarjeta { ultimos4: String },
    Transferencia { banco: String, referencia: String },
}

// `flatten` mete los campos de otro struct en el mismo nivel.
#[derive(Serialize, Deserialize, Debug)]
struct Auditoria {
    creado_por: String,
    version: u32,
}

#[derive(Serialize, Deserialize, Debug)]
struct Documento {
    titulo: String,
    #[serde(flatten)]
    auditoria: Auditoria,
}

fn avanzado() {
    let pagos = vec![
        MetodoPago::Efectivo,
        MetodoPago::Tarjeta { ultimos4: "4242".into() },
        MetodoPago::Transferencia { banco: "X".into(), referencia: "R1".into() },
    ];
    println!("{}", serde_json::to_string(&pagos).unwrap());

    let doc = Documento {
        titulo: "Plan".into(),
        auditoria: Auditoria { creado_por: "ana".into(), version: 2 },
    };
    println!("flatten: {}", serde_json::to_string(&doc).unwrap());

    // JSON sin struct: `Value` (≈ `any` pero seguro). Útil para datos de forma desconocida.
    let mut v: Value = serde_json::from_str(r#"{"a": {"b": [10, 20]}}"#).unwrap();
    println!("a.b[1] = {}", v["a"]["b"][1]); // indexar nunca hace panic: devuelve Null
    println!("no existe = {}", v["x"]["y"]);
    v["nuevo"] = json!({ "ok": true, "lista": [1, 2, 3] }); // macro json!
    println!("{v}");

    // Value → struct tipado cuando ya sabes la forma
    let u: Usuario = serde_json::from_value(json!({"id": 9, "nombre": "Leo", "activo": false})).unwrap();
    println!("{u:?}");
}

fn main() -> serde_json::Result<()> {
    println!("── básico ──");
    basico()?;
    println!("── intermedio ──");
    intermedio();
    println!("── avanzado ──");
    avanzado();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        let u = Usuario { id: 1, nombre: "A".into(), activo: false };
        let s = serde_json::to_string(&u).unwrap();
        assert_eq!(s, r#"{"id":1,"nombre":"A","activo":false}"#);
        assert_eq!(serde_json::from_str::<Usuario>(&s).unwrap(), u);
    }

    #[test]
    fn defaults_y_renombres() {
        let p: CrearPedidoDto = serde_json::from_str(r#"{"clienteId":1,"productos":[],"esUrgente":true}"#).unwrap();
        assert_eq!(p.moneda, "USD");
        assert_eq!(p.cupon, None);
        assert!(p.urgente);
        let s = serde_json::to_string(&p).unwrap();
        assert!(!s.contains("cupon")); // skip_serializing_if
        assert!(s.contains("clienteId"));
    }

    #[test]
    fn campo_obligatorio_falta() {
        let r = serde_json::from_str::<Usuario>(r#"{"id":1}"#);
        assert!(r.unwrap_err().to_string().contains("missing field `nombre`"));
    }

    #[test]
    fn enum_etiquetado() {
        let p: MetodoPago = serde_json::from_str(r#"{"tipo":"tarjeta","ultimos4":"1111"}"#).unwrap();
        assert_eq!(p, MetodoPago::Tarjeta { ultimos4: "1111".into() });
        assert_eq!(serde_json::to_value(MetodoPago::Efectivo).unwrap(), json!({"tipo": "efectivo"}));
    }
}
