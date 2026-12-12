# 58 · Deploy con Docker

> Código de la lección: [tienda/Dockerfile](../tienda/Dockerfile) · [tienda/.dockerignore](../tienda/.dockerignore) · [tienda/config/production.yaml](../tienda/config/production.yaml)
> **La imagen no se construyó en este equipo** (el disco estaba casi lleno: la imagen de compilación de Rust ocupa más de 1 GB). Los archivos y la configuración son los reales del proyecto y de la plantilla de Loco 1.4; los comandos `docker` son los estándar.

<!-- nav -->
[← 57 · OAuth2: iniciar sesión con GitHub o Google](57-oauth2.md) · [Índice](../../README.md#hoja-de-ruta) · [59 · WebSockets (con axum) →](59-websockets.md)
<!-- /nav -->

## Qué vas a aprender

- qué es **desplegar** (*deploy*) una aplicación y qué hace falta en el servidor;
- qué es un **contenedor** y qué es **Docker**: imagen, contenedor, Dockerfile;
- el **Dockerfile** del proyecto línea por línea, y qué es un **multi-stage build**;
- qué **variables de entorno** necesita la tienda en producción y por qué;
- cómo construir la imagen, arrancarla y ejecutar migraciones y tasks dentro de ella;
- una lista de comprobación antes de publicar.

Usa lo visto en las lecciones [40](40-primer-proyecto.md) (entornos y `config/*.yaml`), [44](44-auth-jwt.md) (la clave JWT) y [08](../../samples/08-cargo-y-tests/README.md) (`cargo build --release`).

---

## Conceptos desde cero

### 1. Desplegar: llevar la aplicación a un servidor

Hasta ahora la tienda corre en tu ordenador (`cargo loco start`, `localhost:5150`). **Desplegar** es ponerla en un **servidor** accesible desde internet, de forma que siga funcionando sin ti: arranque sola, use una base de datos de verdad y tenga sus secretos bien guardados.

En ese servidor hace falta:
- **el programa** compilado;
- los archivos que lee al arrancar: **`config/`** y **`assets/`** (vistas, archivos estáticos, traducciones);
- la **configuración de producción** con sus secretos (base de datos, clave JWT...);
- las **librerías del sistema** que el programa necesite.

Que todo eso coincida en tu máquina y en el servidor es la fuente clásica de *"en mi ordenador funciona"*.

### 2. Contenedores y Docker

Un **contenedor** es un paquete con **el programa y todo lo que necesita para ejecutarse** (archivos, librerías del sistema), que se ejecuta **aislado** del resto de la máquina. Se ejecuta igual en tu portátil, en el servidor de un compañero o en la nube.

**Analogía:** un contenedor de mercancías. Da igual lo que lleve dentro: tiene un tamaño estándar y cualquier barco, grúa o camión sabe moverlo.

**Docker** es la herramienta más usada para crear y ejecutar contenedores. Tres palabras:

| Palabra | Qué es | Analogía |
|---|---|---|
| **Dockerfile** | la **receta**: instrucciones para construir la imagen | la receta de un pastel |
| **imagen** | el resultado de la receta: un paquete **inmóvil** con todo dentro | el pastel congelado |
| **contenedor** | una imagen **en ejecución** (puede haber varios de la misma imagen) | una porción servida |

```bash
docker build -t tienda .     # Dockerfile → imagen llamada "tienda"
docker run tienda start      # imagen → contenedor en marcha
```

### 3. El Dockerfile, línea por línea

Se genera con `cargo loco generate deployment docker` (también hay `nginx` y `lambda`). [`Dockerfile`](../tienda/Dockerfile):

```dockerfile
# ── Etapa 1: compilar ─────────────────────────────────────────
FROM rust:1.94.0-slim AS builder        # partir de una imagen con Rust instalado
WORKDIR /usr/src/                       # carpeta de trabajo dentro de la imagen
COPY . .                                # copiar el proyecto (menos lo de .dockerignore)
RUN cargo build --release               # compilar en modo optimizado

# ── Etapa 2: ejecutar ─────────────────────────────────────────
FROM debian:bookworm-slim               # partir de un Linux mínimo, SIN Rust
WORKDIR /usr/app
COPY --from=builder /usr/src/assets assets                                # vistas, estáticos
COPY --from=builder /usr/src/config config                                # configuración
COPY --from=builder /usr/src/target/release/tienda-cli tienda-cli         # el programa
ENTRYPOINT ["/usr/app/tienda-cli"]      # el programa que se ejecuta al arrancar el contenedor
CMD ["start"]                           # argumentos por defecto para ese programa
```

| Instrucción | Qué hace |
|---|---|
| `FROM imagen` | empieza desde otra imagen ya hecha |
| `AS builder` | da nombre a esa etapa para referirse a ella después |
| `WORKDIR` | carpeta en la que se ejecutan las siguientes instrucciones |
| `COPY origen destino` | copia archivos de tu proyecto a la imagen |
| `COPY --from=builder` | copia archivos **de otra etapa** |
| `RUN comando` | ejecuta un comando **al construir** la imagen |
| `ENTRYPOINT` | el programa que se ejecuta **al arrancar** el contenedor |
| `CMD` | los **argumentos por defecto** de ese programa; se sustituyen si escribes otros en `docker run` |

[`.dockerignore`](../tienda/.dockerignore) dice qué **no** copiar con `COPY . .`: `target` (gigabytes de compilaciones), `.git`, el propio `Dockerfile`...

### 4. Multi-stage: compilar en una imagen, ejecutar en otra

El Dockerfile tiene **dos `FROM`**: dos etapas.

- La **etapa 1** (`rust:...-slim`) tiene el compilador de Rust y todas las herramientas: pesa más de 1 GB. Solo sirve para producir `tienda-cli`.
- La **etapa 2** (`debian:bookworm-slim`) es un Linux mínimo. Se copian **solo** el binario, `config` y `assets`. El compilador, el código fuente y las dependencias descargadas **se quedan fuera**.

La imagen final contiene solo lo que hace falta para ejecutar. Es la ventaja de Rust: compila a **un único binario nativo**, sin necesitar Node, `node_modules` ni el compilador en producción. Menos tamaño y menos cosas que puedan tener vulnerabilidades.

### 5. Configuración de producción: variables de entorno

En el contenedor, Loco usa `config/production.yaml` cuando se indica el entorno con **`LOCO_ENV=production`** (lección 40). Ese archivo **no contiene secretos**: los lee de **variables de entorno** con `get_env`:

```yaml
server:
  port: <%= get_env(name="PORT", default="5150") %>
  binding: <%= get_env(name="BINDING", default="0.0.0.0") %>
  host: <%= get_env(name="HOST") %>
database:
  uri: <%= get_env(name="DATABASE_URL") %>
  auto_migrate: <%= get_env(name="DB_AUTO_MIGRATE", default="true") %>
  dangerously_truncate: false
  dangerously_recreate: false
auth:
  jwt:
    secret: <%= get_env(name="JWT_SECRET") %>
    expiration: 604800 # 7 days
```

| Variable | Para qué | Si falta |
|---|---|---|
| **`DATABASE_URL`** | dónde está la base de datos (`postgres://...` o `sqlite://...`) | no hay valor por defecto: no arranca |
| **`JWT_SECRET`** | la clave que firma los tokens (lección 44) | no hay valor por defecto |
| **`HOST`** | la URL pública (se usa en los enlaces de los correos) | no hay valor por defecto |
| `PORT` | puerto (5150 por defecto) | 5150 |
| `BINDING` | en qué dirección escuchar (`0.0.0.0` = todas) | `0.0.0.0` |

Si falta una variable sin valor por defecto, el programa **no arranca** y lo dice (salida real, sin `HOST`):

```text
$ tienda-cli db status -e production
Error: Tera(Error { kind: RenderingError(ReportError { message: "environment variable `HOST` not found and no `default` was given", ... }) })
```

La configuración es una plantilla Tera (lección 50) que se rellena al arrancar; `get_env` sin `default` falla si la variable no existe. Es mejor así que arrancar con un valor vacío.

**¿Por qué `0.0.0.0`?** En desarrollo es `localhost`: solo acepta conexiones de tu propia máquina. Dentro de un contenedor, "tu propia máquina" es el contenedor, y las peticiones llegan **desde fuera** de él: hay que escuchar en todas las direcciones.

**¿Por qué variables y no el YAML?** Porque el YAML va en el repositorio y en la imagen: cualquiera que los vea vería los secretos. Las variables se dan **al arrancar** y no quedan escritas en ningún archivo.

En `development.yaml` la clave JWT está escrita a mano (`secret: Hh0dAMxmFdP7yQuUj1JH`). Está bien para desarrollo, pero **en producción tiene que ser otra**, larga y aleatoria: con la de desarrollo, cualquiera que lea el repositorio podría fabricar tokens de cualquier usuario.

```bash
openssl rand -base64 48      # una forma de generar una clave aleatoria
```

### 6. Construir y arrancar

```bash
docker build -t tienda .

docker run -p 5150:5150 \
  -e LOCO_ENV=production \
  -e DATABASE_URL='postgres://usuario:clave@servidor-bd:5432/tienda' \
  -e JWT_SECRET='...clave larga y aleatoria...' \
  -e HOST='https://tienda.example.com' \
  tienda start
```

- **`-p 5150:5150`**: conecta el puerto 5150 de tu máquina con el 5150 del contenedor.
- **`-e NOMBRE=valor`**: define una variable de entorno dentro del contenedor.
- **`tienda start`**: la imagen y, detrás, los **argumentos** para el `ENTRYPOINT`. El contenedor ejecuta `/usr/app/tienda-cli start`.

**Ojo con el `start`.** El `ENTRYPOINT` es solo `tienda-cli`, sin argumentos. Ejecutar el binario sin argumentos muestra la ayuda y termina (salida real):

```text
$ tienda-cli
The one-person framework for Rust

Usage: tienda-cli [OPTIONS] <COMMAND>

Commands:
  start       Start an app
  ...
```

Por eso el Dockerfile termina con **`CMD ["start"]`**: si no escribes nada detrás de `tienda`, se usa `start`. Si escribes algo (`tienda db migrate`), eso **sustituye** al `start`. Sin esa línea, `docker run ... tienda` arrancaría, imprimiría la ayuda y se pararía.

**El mismo binario sirve para todo**, cambiando los argumentos:

```bash
docker run ... tienda db migrate                     # aplicar migraciones
docker run ... tienda task limpiar_mascotas especie:pez dry:si
docker run ... tienda start --worker                 # un proceso worker (lección 47)
docker run ... tienda scheduler --config config/scheduler.yaml   # el scheduler (lección 48)
```

**SQLite en un contenedor.** Todo lo que se escribe dentro de un contenedor **se pierde al borrarlo**. Si usas SQLite, el archivo tiene que vivir en un **volumen** (una carpeta de fuera montada dentro): `-v /datos/tienda:/datos -e DATABASE_URL='sqlite:///datos/tienda.sqlite?mode=rwc'`. Con varios servidores, mejor PostgreSQL.

### 7. Antes de publicar

- [ ] `JWT_SECRET` nueva, larga y aleatoria; nunca la de desarrollo.
- [ ] `DATABASE_URL` apuntando a la base de datos de producción, con copias de seguridad.
- [ ] HTTPS delante (un proxy como nginx o el balanceador de tu proveedor); la app escucha en HTTP dentro.
- [ ] `cors.allow_origins` con la dirección real del frontend (lección 53).
- [ ] Mailer con un SMTP real (lección 50) y storage persistente, no `mem` (lección 51).
- [ ] `workers.mode: BackgroundQueue` y el proceso `start --worker` si hay trabajos importantes (lección 47).
- [ ] Un solo scheduler arrancado (lección 48).
- [ ] Los secretos, en variables de entorno o en el gestor de secretos del proveedor; nunca en el repositorio.

---

## Qué hay en el código

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | Leer [Dockerfile](../tienda/Dockerfile) y [.dockerignore](../tienda/.dockerignore) | Las dos etapas (secciones 3 y 4) |
| 🟡 Intermedio | Comparar [production.yaml](../tienda/config/production.yaml) con `development.yaml`; ejecutar `tienda-cli` sin argumentos | Variables de entorno y el `start` (secciones 5 y 6) |
| 🔴 Avanzado | Con espacio en disco: `docker build`, arrancar con PostgreSQL y lanzar `db migrate` en el contenedor | El ciclo completo (sección 6) |

**Del código, lo que no se ha explicado arriba:**
- La plantilla del generador tiene un bloque extra (instalar Node y compilar `frontend/`) que solo se añade a proyectos con frontend en JavaScript; este no lo tiene.
- `auto_migrate: true` en producción hace que el servidor aplique las migraciones pendientes al arrancar. Es cómodo; en equipos grandes se prefiere lanzar `db migrate` como un paso aparte y controlado.
- `dangerously_truncate` y `dangerously_recreate` están a `false` en producción: con `true`, **borrarían los datos** al arrancar (son para tests, lección 46).

## Si vienes de NestJS

| NestJS (Node) | Loco (Rust) |
|---|---|
| `FROM node:20` + `npm ci` + `npm run build` + `node dist/main.js` | compilar con `rust:` y ejecutar el binario en `debian:slim` |
| la imagen final necesita Node y `node_modules` | la imagen final solo necesita el binario, `config` y `assets` |
| `.env` + `ConfigModule` | `config/production.yaml` + `get_env(...)` |
| `NODE_ENV=production` | `LOCO_ENV=production` |
| `npm run migration:run` | `tienda-cli db migrate` (o `auto_migrate`) |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| El contenedor imprime la ayuda y se para | No hay `CMD ["start"]` y no pasaste comando | Añadir `CMD ["start"]` al Dockerfile, o `docker run ... tienda start` |
| `environment variable X not found and no default was given` | `DATABASE_URL`, `JWT_SECRET` o `HOST` sin definir | Pasarlas con `-e` |
| Funciona dentro pero no se puede conectar desde fuera | Escucha en `localhost` dentro del contenedor | `BINDING=0.0.0.0` (ya es el valor por defecto en producción) |
| `Template not found` o falta un archivo estático | No se copió `assets` a la imagen final | `COPY --from=builder /usr/src/assets assets` |
| Los datos desaparecen al recrear el contenedor | SQLite dentro del contenedor | Volumen (`-v`) o PostgreSQL |
| La compilación en Docker tarda muchísimo cada vez | `COPY . .` invalida la caché de Docker con cualquier cambio | Aceptable al principio; se optimiza copiando primero solo `Cargo.toml`/`Cargo.lock` |
| Cualquiera puede fabricar tokens | Se desplegó con la clave JWT de desarrollo | `JWT_SECRET` nueva y aleatoria |

## Cómo funciona por dentro

**Capas.** Cada instrucción del Dockerfile crea una **capa** (los cambios de archivos que produjo). Docker guarda las capas y, si una instrucción y sus archivos no han cambiado, reutiliza la capa sin repetirla. Por eso el orden importa: lo que cambia poco (dependencias) debería ir antes que lo que cambia mucho (tu código).

**Aislamiento sin máquina virtual.** Un contenedor no es un ordenador virtual completo: comparte el núcleo (*kernel*) de Linux con la máquina, pero ve solo sus propios archivos, procesos y red. Por eso arranca en milisegundos y gasta muy poca memoria extra.

**El binario no depende de Rust.** `cargo build --release` produce código máquina (lección 08) que solo necesita algunas librerías básicas del sistema (como la librería C), que `debian:bookworm-slim` ya trae. El compilador no hace falta para ejecutar.

## Resumen

- **Desplegar** es poner la app en un servidor con su configuración y secretos de producción.
- Un **contenedor** empaqueta el programa con todo lo que necesita; **Docker** los construye (**Dockerfile → imagen**) y ejecuta (**imagen → contenedor**).
- `cargo loco generate deployment docker` crea un Dockerfile **multi-stage**: se compila en una imagen con Rust y se ejecuta en una mínima con solo el binario, `config` y `assets`.
- En producción: **`LOCO_ENV=production`** y los secretos por **variables de entorno** (`DATABASE_URL`, `JWT_SECRET`, `HOST`). Nunca la clave JWT de desarrollo.
- Se arranca con **`docker run ... tienda`**: `CMD ["start"]` pone `start` por defecto (sin él, solo mostraría la ayuda). El mismo binario ejecuta migraciones, tasks, workers y el scheduler.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Deploy](../../glosario/58-deploy/deploy.md) · [Docker](../../glosario/58-deploy/docker.md) · [Contenedor](../../glosario/58-deploy/contenedor.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 57 · OAuth2: iniciar sesión con GitHub o Google](57-oauth2.md) · [Índice](../../README.md#hoja-de-ruta) · [59 · WebSockets (con axum) →](59-websockets.md)
<!-- /nav -->
