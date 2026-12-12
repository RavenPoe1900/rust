# Docker

> Lección [58 · Deploy con Docker](../../loco/lecciones/58-deploy.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Docker** es la herramienta más usada para crear y ejecutar contenedores. Un **Dockerfile** es la receta (`FROM`, `COPY`, `RUN`, `ENTRYPOINT`); `docker build -t nombre .` produce una **imagen**, y `docker run nombre` arranca un **contenedor**. En Loco, `cargo loco generate deployment docker` genera el Dockerfile.

## Ejemplos

```dockerfile
FROM rust:1.83 AS build
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=build /app/target/release/tienda-cli ./
COPY config ./config
CMD ["./tienda-cli", "start"]
```

## Para profundizar

Docker es una plataforma de contenedores: empaqueta una aplicación con su sistema de archivos y dependencias en una **imagen** inmutable y por capas, descrita en un `Dockerfile`, que se ejecuta de forma idéntica en cualquier host con un runtime OCI.

- **Multi-stage build**: una etapa con la *toolchain* de Rust compila y la etapa final copia solo el binario a una base mínima (`debian:bookworm-slim`, `distroless` o `scratch` con musl). Pasa de imágenes de más de 1 GB a unas decenas de MB, con menos superficie de ataque.
- **Caché de capas**: copiar primero `Cargo.toml`/`Cargo.lock` y compilar las dependencias (o usar `cargo-chef`) evita recompilarlas cuando solo cambia el código.
- **Buenas prácticas**: ejecutar con un usuario sin privilegios (`USER`), no incluir secretos en la imagen (se inyectan en ejecución), fijar versiones de las imágenes base y añadir un `HEALTHCHECK`.
- **Configuración en Loco**: `LOCO_ENV`, `DATABASE_URL` y el *binding* a `0.0.0.0` (no `localhost`) para que el puerto sea accesible desde fuera del contenedor.
