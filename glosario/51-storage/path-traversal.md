# Path traversal

> Lección [51 · Storage y subida de archivos](../../loco/lecciones/51-storage.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Path traversal** ("recorrer rutas") es un ataque en el que se envía un nombre de archivo como `../../etc/passwd` para **salir de la carpeta permitida** y leer o sobrescribir otros archivos del servidor. `..` significa "la carpeta de arriba". Se evita aceptando solo nombres simples (letras, números, `.`, `-`, `_`, sin `/` y sin empezar por `.`) o generando el nombre en el servidor.

## Ejemplos

```rust
// nombre enviado por el usuario: "../../etc/passwd"
let malo = format!("uploads/{nombre}");          // MAL: sale de uploads/

// BIEN: nombre propio, conservando solo la extensión
let ext = Path::new(&nombre).extension().and_then(|e| e.to_str()).unwrap_or("bin");
let ruta = format!("uploads/{}.{ext}", uuid::Uuid::new_v4());
```

## Para profundizar

El *path traversal* (o *directory traversal*, CWE-22) es una vulnerabilidad en la que una ruta construida con datos del usuario contiene secuencias como `../`, rutas absolutas o variantes codificadas (`%2e%2e%2f`) que permiten acceder a archivos fuera del directorio previsto.

- **Impacto**: lectura de archivos sensibles (`/etc/passwd`, `.env`, claves) o escritura arbitraria (sobrescribir configuración o código).
- **Defensas, de mejor a peor**: (1) no usar nombres del usuario: generar identificadores propios y guardar el nombre original solo como metadato; (2) aceptar solo un nombre de archivo (`Path::file_name()`) validado contra una lista blanca de caracteres; (3) canonicalizar la ruta (`canonicalize`) y verificar que empieza por el directorio base.
- **Detalles en Rust**: `Path::join` con una ruta absoluta **reemplaza** la base (`Path::new("/uploads").join("/etc/passwd")` da `/etc/passwd`). Comprobar `Component::ParentDir` y `Component::RootDir` detecta los casos más comunes.
