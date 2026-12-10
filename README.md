# Mouse Moover

App de bandeja para Windows que mantiene la sesión activa cuando no hay
actividad del usuario. Hace una micro-actividad (mueve el cursor 2 px o envía
F15) para reiniciar el temporizador de inactividad y evitar que se apague la
pantalla o el sistema entre en suspensión.

Construida con **Tauri v2** y **Rust**. Sin ventana ni frontend: vive en el área
de notificación (bandeja del sistema).

## Uso

1. Abre `Mouse Moover` (o el instalador).
2. Aparece un icono de mouse en el área de notificación.
3. Clic (izquierdo o derecho) abre el menú.

## Menú

- **Activo** — activa o pausa el monitoreo.
- **Inactividad** — umbral de espera: 1, 2, 3, 5 o 10 minutos.
- **Método** — cómo se hace la actividad: Mouse, F15 o Ambos.
- **Mantener pantalla encendida** — evita que se apague la pantalla.
- **Iniciar con Windows** — arranque automático al iniciar sesión.
- **Salir** — cierra la app.

La configuración se guarda en `%APPDATA%\com.frangzz.mousemoover\config.json`.

## Tooltip

Al pasar el mouse por el icono se muestra el estado y los contadores:

```
Mouse Moover — Activo
Inactividad: 87s / 120s
Movimientos: 12
Fallos: 0
Último: 14:32:10
```

## Ubicación del icono

El icono es **monocromo** (contorno blanco o negro según el tema de Windows).
En Windows 11 puede arrancar en el desbordamiento (`^`) del área de
notificación. Arrastralo una vez a la barra, junto a wifi/volumen y el reloj,
para fijarlo; Windows lo recuerda.

## Cómo funciona

- Un hilo en segundo plano revisa la inactividad cada segundo.
- Si está activo, la sesión no está bloqueada y la inactividad supera el
  umbral, envía la actividad.
- Mientras corre, `SetThreadExecutionState` evita la suspensión (y la pantalla
  apagada si está configurado).
- La sesión bloqueada se detecta con `OpenInputDesktop`.

## Desarrollo

Requisitos: Rust estable, Node.js y la CLI de Tauri.

```bash
npm install
npm run tauri dev
```

Compilar instalador:

```bash
npm run tauri build
```

Salida en `src-tauri/target/release/bundle/nsis/`.

## Stack

- Tauri v2 (`tray-icon`)
- `tauri-plugin-autostart`
- `winapi` (Win32: `GetLastInputInfo`, `SendInput`, `SetThreadExecutionState`,
  `OpenInputDesktop`)
- `serde` / `serde_json`

## Notas

- Solo Windows.
- La app no pide permisos de administrador. El inicio automático usa
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (per-usuario).
