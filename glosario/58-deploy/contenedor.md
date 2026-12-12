# Contenedor

> Lección [58 · Deploy con Docker](../../loco/lecciones/58-deploy.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **contenedor** es un paquete con **un programa y todo lo que necesita para ejecutarse** (archivos, librerías del sistema), que se ejecuta aislado del resto de la máquina y funciona igual en cualquier sitio. Se crea a partir de una **imagen** (el paquete inmóvil); un contenedor es una imagen en ejecución. Analogía: un contenedor de mercancías, que cualquier barco o camión sabe mover.

## Ejemplos

```bash
docker build -t tienda .                                   # crea la imagen
docker run -p 5150:5150 -e LOCO_ENV=production tienda      # arranca un contenedor
docker ps                                                  # lista los que corren
```

## Para profundizar

Un contenedor es una instancia en ejecución de una imagen: uno o varios procesos aislados mediante primitivas del kernel de Linux, con **namespaces** (vista propia de procesos, red, sistema de archivos y usuarios) y **cgroups** (límites de CPU y memoria). Comparte el kernel del host, a diferencia de una máquina virtual.

- **Efímero**: el sistema de archivos del contenedor se pierde al eliminarlo. Los datos persistentes van en **volúmenes** o en servicios externos (base de datos, almacenamiento de objetos).
- **Proceso principal**: el proceso con PID 1 recibe las señales (SIGTERM al parar). La aplicación debe gestionarla para un apagado ordenado; si no, el contenedor se mata con SIGKILL tras el periodo de gracia.
- **Límites de recursos**: si se supera el límite de memoria, el kernel mata el proceso (OOM kill).
- **Orquestación**: Docker Compose (local), Kubernetes, ECS o Fly.io gestionan réplicas, red, reinicios y despliegues.
