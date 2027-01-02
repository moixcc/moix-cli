# Herramienta para desplegar aplicaciones en la plataforma MOIX.

Disponible la versión comprimida con `upx` para
[Linux](https://github.com/moixcc/moix-cli/releases),
[Window](https://github.com/moixcc/moix-cli/releases)y
[MacOS](https://github.com/moixcc/moix-cli/releases)

## Objetivos

1. Crear una aplicación optimizada para desplegar en nuestra
   [plataforma MOIX](https://www.moix.cc).
2. Ser multiplataforma y con el mínimo de dependencias.
3. Priorizar el uso mínimo de recursos y con una capa de seguridad.

## Ruta de desarrollo

- Moix - Ejecución y herramientas en local
  - [x] `new DIR_NAME`: Crea un proyecto nuevo.
  - [x] `b64 FILE_PATH`: Convertir archivos a `Base 64` (.txt)
  - [ ] `build`: Genera un `index.html` integrando
        `build.html`, `assets/{css/*, js/*, icons.svg}` y `templates/*`.
  - [ ] `dev PORT`: Inicia un servidor HTTP.

- Funtor - Plataforma MOIX para IoT
  - [ ] `deploy`: Publicar en el servidor remoto usando
        `config.json` y `dev.json`.
  - [ ] `cdn FILE_PATH`: Publicar en servidor remoto archivos
        estáticos y requiere `mimetype` en `config.json`.
  - [ ] API con el lenguaje embebido [Rhai](https://rhai.rs/) a peticiones web.

- Nobit - Base de datos contable
  - [ ] Capa para aplicar metodologías contables en los datos.
  - [ ] Capa de control de usuarios y sesiones.
  - [ ] Capa de seguridad y herramientas.
  - [ ] Capa de permisos a funcionalidades.

## Etapas de desarrollo

### Sol: Etapa experimental

```bash
cargo install --git https://github.com/moixcc/moix-cli.git --branch dev
```

> No se recomienda su uso para el desarrollo o documentación
> por ser propenso a multiples cambios.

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

- [Documentación en el código fuente.](https://docs.rs/moix-cli)
