//! Módulo en archivo propio: `mod inventario;` en main.rs carga este archivo.
//! Para submódulos: `src/inventario/mod.rs` o `src/inventario.rs` + `src/inventario/xxx.rs`.

// Campos privados: desde fuera solo se puede crear con `Producto::new`,
// así garantizamos que el stock nunca empieza negativo ni el nombre vacío.
#[derive(Debug)]
pub struct Producto {
    nombre: String,
    stock: u32,
}

impl Producto {
    pub fn new(nombre: &str, stock: u32) -> Option<Self> {
        if nombre.is_empty() {
            return None;
        }
        Some(Self { nombre: nombre.to_string(), stock })
    }

    pub fn nombre(&self) -> &str {
        &self.nombre // "getter": lectura pública, escritura privada
    }

    pub fn stock(&self) -> u32 {
        self.stock
    }

    pub fn vender(&mut self, cantidad: u32) -> Result<(), String> {
        if cantidad > self.stock {
            return Err(format!("stock insuficiente de {}", self.nombre));
        }
        self.stock -= cantidad;
        auditoria::registrar(&self.nombre, cantidad);
        Ok(())
    }
}

// Submódulo privado: solo visible dentro de `inventario`.
mod auditoria {
    pub(super) fn registrar(nombre: &str, cantidad: u32) {
        println!("  [auditoría] vendidos {cantidad} de {nombre}");
    }
}
