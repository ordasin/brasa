# Cambios

Qué trae cada versión y para qué sirve. Todas son experimentales y solo se han
probado en una Radeon RX 6600 con Windows 11.

## 0.5.1

### Cambiado

- **RSR ya no se puede poner en los perfiles.** Para evitar que un perfil te deje
  encendido el escalado por GPU, que en una prueba no se dejaba apagar. RSR lo
  necesita, aunque no está confirmado que sea la causa. Sigue disponible en Gráficos.

### Corregido

- **RSR vuelve al cerrar el juego.** Si la tenías puesta y un perfil enciende Boost o
  la nitidez, el driver la apaga. Brasa te la devuelve al terminar.

## 0.5.0

### Añadido

- **Límite de potencia.** Sirve para que la gráfica gaste y caliente menos, o para
  dejarle más margen a cambio de más calor y ruido.
- **Curva del ventilador.** Decides a qué velocidad gira según la temperatura: más
  silencio o más frío. Los puntos se arrastran o se mueven con las flechas.
- **Zero RPM.** Eliges si el ventilador se para cuando la gráfica está fría.
- **Lista de cambios y doble confirmación.** Ves lo que vas a cambiar y hay que pulsar
  Aplicar dos veces, para no tocar el hardware por error.
- **Valores de fábrica.** Quita de una vez todos los ajustes de la gráfica, también los
  hechos en Adrenalin.
- **Protecciones.** Solo se aceptan valores que permite el driver, y el ventilador no
  puede bajar al subir la temperatura. Si algo falla, Brasa intenta dejarlo como estaba.

### Corregido

- **Brasa ya no da por hecho un cambio que el driver ignora.** Los interruptores de
  pantalla se vuelven a leer después de cambiarlos y, si no se han aplicado, te avisa.
- **Mover un punto del ventilador ya no da error.** El driver pide 5 °C entre puntos y la
  curva de fábrica de la RX 6600 no lo cumple. Brasa separa los demás hacia el lado frío.

## 0.4.0

### Añadido

- **Perfiles por juego.** Cada juego puede tener sus propios ajustes gráficos, sin
  cambiarlos a mano cada vez. Se ponen al abrirlo y se quitan al cerrarlo.
- **Agregar juegos.** Eliges un programa que tengas abierto o buscas su archivo.
- **Recuperación tras un corte.** Si el equipo se apaga de golpe con un juego abierto,
  tus ajustes vuelven la próxima vez que abras Brasa.
- **Al salir de Brasa se devuelven tus ajustes.** Aunque el juego siga abierto.
- **Respeto a tus cambios.** Lo que toques a mano mientras juegas se queda como lo dejaste.
- **Detección sin tocar el juego.** Brasa solo mira la lista de programas de Windows; no
  lee ni modifica el juego.

### Corregido

- **Funciones incompatibles.** El driver apaga Anti-Lag o Boost al encender Chill, sin
  avisar. El editor de perfiles ahora lo muestra: al encender una, apaga la otra.

## 0.3.0

### Añadido

- **Sincronización vertical.** Evita que la imagen se vea cortada. Tiene cuatro modos.
- **Antialiasing.** Suaviza los bordes dentados. Se eligen modo, nivel y método.
- **Filtrado anisótropo, de 2x a 16x.** Da más nitidez a las texturas vistas de lado.
- **Teselación.** Permite limitar el detalle de la geometría para ganar rendimiento.
- **FSR forzado por el driver.** Usa una versión más reciente de FSR en juegos compatibles.
- **Borrar la caché de sombreadores.** Puede arreglar tirones o fallos de imagen en un
  juego. Pide una segunda pulsación.
- **Modo de escalado.** Decide si una resolución menor mantiene la proporción, llena la
  pantalla o queda centrada.
- **Profundidad y formato de color.** Solo aparecen los que admite tu monitor.
- **Color de la pantalla.** Temperatura, brillo, tono, contraste y saturación, con un
  botón para restablecerlos.

## 0.2.0

- **Niveles ajustables.** Nitidez, Chill, Boost, RSR y límite de FPS dejan de ser solo un
  interruptor: puedes elegir cuánto.

## 0.1.0

- Primera versión: datos de la gráfica en directo e interruptores de sus funciones.
