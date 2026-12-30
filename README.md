# MOIX

## Objetivos

1. Crear una aplicación optimizada para desplegar en nuestra [plataforma MOIX](https://www.moix.cc).
2. Ser multiplataforma y con el mínimo de dependencias.
3. Priorizar el uso mínimo de recursos y con una capa de seguridad.

## Ruta de desarrollo

- Moix - Ejecución y herramientas en local
  - [ ] new: Crea un proyecto nuevo.
  - [ ] b64: Convertir archivos a base 64 (.txt)
  - [ ] dev: Inicia un servidor HTTP.
  - [ ] build: Genera un `index.html` integrando `assets`.

- Funtor - Plataforma MOIX para IoT
  - [ ] cdn: Publicar en servidor remoto archivos estáticos.
  - [ ] deploy: Publicar en el servidor remoto usando `config.json`.

- Nobit - Base de datos contable
  - [ ] Aplicar metodologías contables para la administración de datos.

## Etapas de desarrollo

### Sol: Etapa experimental

```bash
cargo install --git https://github.com/moixcc/moix-cli.git --branch dev
```

> No se recomienda su uso para el desarrollo o documentación por ser propenso a multiples cambios.

### Lua: Etapa de prueba

```bash
cargo install --git https://github.com/moixcc/moix-cli.git
```

> Se tiene máximo 30 días para pruebas en busca de errores u otros.

### Pacha: Etapa en producción

```bash
cargo install --locked moix-cli
```

> La versión más estable y lista para usar en producción.

## Referencias
