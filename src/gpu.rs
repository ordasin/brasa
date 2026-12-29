//! La grafica: identidad, metricas y funciones, con sus interruptores y niveles.
use crate::adlx::{Adlx, Com, com, get, range, sys::*, text};

#[derive(Clone, Default)]
pub struct Info {
    pub name: String,
    pub vram_mb: u32,
    pub vram_type: String,
    pub software: String,
    pub driver: String,
    pub adlx: String,
    pub cpu: String,
    pub ram_mb: u32,
}

/// Un valor ajustable dentro de una funcion, con los limites que da el driver.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    pub label: &'static str,
    pub unit: &'static str,
    pub value: i32,
    pub min: i32,
    pub max: i32,
    pub step: i32,
}
impl Level {
    /// El valor permitido mas cercano.
    pub fn snap(&self, v: i32) -> i32 {
        let step = self.step.max(1);
        let near = self.min + (v.clamp(self.min, self.max) - self.min + step / 2) / step * step;
        if near > self.max { near - step } else { near }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    On(bool),
    /// Posicion del nivel dentro de la funcion y valor nuevo.
    Level(usize, i32),
}

/// Una funcion de Adrenalin tal y como la ve el driver en este equipo.
#[derive(Clone)]
pub struct Feature {
    pub group: String,
    pub name: &'static str,
    pub supported: bool,
    /// `None` cuando la funcion no es un interruptor.
    pub enabled: Option<bool>,
    pub detail: String,
    pub levels: Vec<Level>,
}

impl Feature {
    /// Anticipa en pantalla un cambio que se acaba de pedir.
    pub fn apply(&mut self, change: Change) {
        match change {
            Change::On(on) => self.enabled = Some(on),
            Change::Level(i, v) => {
                for (k, l) in self.levels.iter_mut().enumerate() {
                    // En Chill el minimo y el maximo se empujan para no cruzarse.
                    if k == i || (k > i && l.value < v) || (k < i && l.value > v) {
                        l.value = v;
                    }
                }
            }
        }
    }
    pub fn writable(&self) -> bool {
        let graphics = self.group == "Gráficos" && self.name != "FSR forzado por el driver";
        let display = self.group.starts_with("Pantalla") && !matches!(self.name, "HDCP" | "Vari-Bright");
        self.supported && self.enabled.is_some() && (graphics || display)
    }
    pub fn status(&self) -> &'static str {
        match (self.supported, self.enabled) {
            (false, _) => "No disponible",
            (_, Some(true)) => "Activado",
            (_, Some(false)) => "Desactivado",
            _ => "Disponible",
        }
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Metrics {
    pub usage: Option<f64>,
    pub clock: Option<i32>,
    pub vram_clock: Option<i32>,
    pub temp: Option<f64>,
    pub hotspot: Option<f64>,
    pub mem_temp: Option<f64>,
    pub power: Option<f64>,
    pub fan: Option<i32>,
    pub vram_used: Option<i32>,
    pub voltage: Option<i32>,
    pub cpu: Option<f64>,
    pub ram_mb: Option<i32>,
    pub fps: Option<i32>,
}

pub const CSV_HEADER: &str = "epoch_ms;uso_gpu;mhz_gpu;mhz_vram;temp;punto_caliente;vatios;rpm;vram_mb;mv;uso_cpu;ram_mb;fps";

impl Metrics {
    /// La grafica no dio ningun dato.
    pub fn is_empty(&self) -> bool {
        self.usage.is_none() && self.clock.is_none() && self.temp.is_none() && self.power.is_none()
    }
    pub fn write_csv(&self, out: &mut impl std::io::Write) -> std::io::Result<()> {
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
        // Una sola escritura por fila: un corte no deja lineas a medias.
        let mut row = format!("{ms}");
        let i = |v: Option<i32>| v.map(f64::from);
        // Una celda vacia significa que el driver no dio el dato.
        for v in [
            self.usage, i(self.clock), i(self.vram_clock), self.temp, self.hotspot, self.power, i(self.fan),
            i(self.vram_used), i(self.voltage), self.cpu, i(self.ram_mb), i(self.fps),
        ] {
            match v {
                Some(v) => row += &format!(";{v:.1}"),
                None => row.push(';'),
            }
        }
        row.push('\n');
        out.write_all(row.as_bytes())
    }
}

// El orden importa: los campos se liberan de arriba abajo y `adlx` debe ser el ultimo.
pub struct Gpu {
    perf: Com<IADLXPerformanceMonitoringServices>,
    gpu: Com<IADLXGPU>,
    adlx: Adlx,
}

impl Gpu {
    pub fn open() -> Result<Self, String> {
        let adlx = Adlx::new()?;
        let list = com!(adlx, GetGPUs).ok_or("El driver no devuelve la lista de graficas")?;
        let p = list.raw();
        // SAFETY: `p` esta viva; Size no tiene mas requisitos.
        let n = unsafe { ((*(*p).vt).Size)(p) };
        let gpus: Vec<_> = (0..n).filter_map(|i| com!(list, At_GPUList, i)).collect();
        // Con varias graficas se prefiere la que tiene mas memoria (la dedicada).
        let gpu = gpus
            .into_iter()
            .max_by_key(|g| get!(g, TotalVRAM).unwrap_or(0u32))
            .ok_or("No hay ninguna grafica AMD activa")?;
        let perf = com!(adlx, GetPerformanceMonitoringServices).ok_or("El driver no ofrece metricas")?;
        Ok(Self { perf, gpu, adlx })
    }

    pub fn info(&self) -> Info {
        let g2 = self.gpu.cast::<IADLXGPU2>();
        Info {
            name: text!(self.gpu, Name).unwrap_or_default(),
            vram_mb: get!(self.gpu, TotalVRAM).unwrap_or(0),
            vram_type: text!(self.gpu, VRAMType).unwrap_or_default(),
            software: g2.as_ref().and_then(|g| text!(g, AMDSoftwareVersion)).unwrap_or_default(),
            driver: g2.as_ref().and_then(|g| text!(g, DriverVersion)).unwrap_or_default(),
            adlx: self.adlx.version.clone(),
            cpu: crate::window::cpu_name(),
            ram_mb: get!(self.adlx, TotalSystemRAM).unwrap_or(0),
        }
    }

    pub fn metrics(&self) -> Metrics {
        let mut m = Metrics::default();
        if let Some(g) = com!(self.perf, GetCurrentGPUMetrics, self.gpu.raw()) {
            m.usage = get!(g, GPUUsage);
            m.clock = get!(g, GPUClockSpeed);
            m.vram_clock = get!(g, GPUVRAMClockSpeed);
            m.temp = get!(g, GPUTemperature);
            m.hotspot = get!(g, GPUHotspotTemperature);
            m.power = get!(g, GPUTotalBoardPower).or_else(|| get!(g, GPUPower));
            m.fan = get!(g, GPUFanSpeed);
            m.vram_used = get!(g, GPUVRAM);
            m.voltage = get!(g, GPUVoltage);
            m.mem_temp = g.cast::<IADLXGPUMetrics1>().and_then(|g| get!(g, GPUMemoryTemperature));
        }
        if let Some(s) = com!(self.perf, GetCurrentSystemMetrics) {
            m.cpu = get!(s, CPUUsage);
            m.ram_mb = get!(s, SystemRAM);
        }
        m.fps = com!(self.perf, GetCurrentFPS).and_then(|f| get!(f, FPS));
        m
    }

    /// Unica via de escritura: enciende, apaga o cambia el nivel de una funcion.
    pub fn set(&self, group: &str, name: &str, change: Change) -> Result<(), String> {
        let on = match change {
            Change::On(on) => on,
            Change::Level(i, v) => return self.set_level(name, i, v),
        };
        if group.starts_with("Pantalla") {
            return self.set_display(group, name, on);
        }
        let s = com!(self.adlx, Get3DSettingsServices).ok_or("El driver no ofrece ajustes gráficos")?;
        let g = self.gpu.raw();
        macro_rules! put {
            ($x:expr) => {{
                let x = $x.ok_or("El driver no ofrece esta función")?;
                if get!(x, IsSupported) != Some(true) {
                    return Err("Esta gráfica no admite la función".into());
                }
                let p = x.raw();
                // SAFETY: `p` esta viva y la firma viene de las cabeceras oficiales.
                unsafe { ((*(*p).vt).SetEnabled)(p, on) }
            }};
        }
        let r = match name {
            "Anti-Lag" => put!(com!(s, GetAntiLag, g)),
            "Chill" => put!(com!(s, GetChill, g)),
            "Boost" => put!(com!(s, GetBoost, g)),
            "Nitidez de imagen (RIS)" => put!(com!(s, GetImageSharpening, g)),
            "Super Resolution (RSR)" => put!(com!(s, GetRadeonSuperResolution)),
            "Fluid Motion Frames (AFMF)" => {
                put!(s.cast::<IADLX3DSettingsServices1>().and_then(|s| com!(s, GetAMDFluidMotionFrames)))
            }
            "Enhanced Sync" => put!(com!(s, GetEnhancedSync, g)),
            "Límite de FPS (FRTC)" => put!(com!(s, GetFrameRateTargetControl, g)),
            "Antialiasing morfológico" => put!(com!(s, GetMorphologicalAntiAliasing, g)),
            "Filtrado anisótropo" => put!(com!(s, GetAnisotropicFiltering, g)),
            _ => return Err(format!("«{name}» no se puede cambiar todavía")),
        };
        // 1 significa que ya estaba en ese estado.
        if r == 0 || r == 1 { Ok(()) } else { Err(format!("El driver rechazó el cambio (error {r})")) }
    }

    fn set_level(&self, name: &str, i: usize, v: i32) -> Result<(), String> {
        let s = com!(self.adlx, Get3DSettingsServices).ok_or("El driver no ofrece ajustes gráficos")?;
        let g = self.gpu.raw();
        let missing = "El driver no ofrece esta función";
        macro_rules! put {
            ($x:expr, $range:ident, $set:ident) => {{
                let x = $x.ok_or(missing)?;
                let r = range!(x, $range).ok_or("El driver no indica los límites")?;
                if !(r.minValue..=r.maxValue).contains(&v) {
                    return Err(format!("El valor debe estar entre {} y {}", r.minValue, r.maxValue));
                }
                let p = x.raw();
                // SAFETY: `p` esta viva y la firma viene de las cabeceras oficiales.
                unsafe { ((*(*p).vt).$set)(p, v) }
            }};
        }
        let r = match (name, i) {
            ("Chill", 0 | 1) => {
                let x = com!(s, GetChill, g).ok_or(missing)?;
                let other: i32 = if i == 0 { get!(x, GetMaxFPS) } else { get!(x, GetMinFPS) }.unwrap_or(v);
                // Primero se aparta el otro extremo; el driver no admite un minimo mayor que el maximo.
                let crossed = if i == 0 { v > other } else { v < other };
                let low = || Ok::<_, String>(put!(Some(x.cast::<IADLX3DChill>().ok_or(missing)?), GetFPSRange, SetMinFPS));
                let high = || Ok::<_, String>(put!(Some(x.cast::<IADLX3DChill>().ok_or(missing)?), GetFPSRange, SetMaxFPS));
                if crossed {
                    let r = if i == 0 { high()? } else { low()? };
                    if r > 1 {
                        return Err(format!("El driver rechazó el cambio (error {r})"));
                    }
                }
                if i == 0 { low()? } else { high()? }
            }
            ("Boost", 0) => put!(com!(s, GetBoost, g), GetResolutionRange, SetResolution),
            ("Nitidez de imagen (RIS)", 0) => put!(com!(s, GetImageSharpening, g), GetSharpnessRange, SetSharpness),
            ("Super Resolution (RSR)", 0) => put!(com!(s, GetRadeonSuperResolution), GetSharpnessRange, SetSharpness),
            ("Límite de FPS (FRTC)", 0) => put!(com!(s, GetFrameRateTargetControl, g), GetFPSRange, SetFPS),
            _ => return Err(format!("«{name}» no tiene ese nivel")),
        };
        if r == 0 || r == 1 { Ok(()) } else { Err(format!("El driver rechazó el cambio (error {r})")) }
    }

    fn set_display(&self, group: &str, name: &str, on: bool) -> Result<(), String> {
        let s = com!(self.adlx, GetDisplaysServices).ok_or("El driver no ofrece ajustes de pantalla")?;
        let list = com!(s, GetDisplays).ok_or("El driver no devuelve las pantallas")?;
        let p = list.raw();
        // SAFETY: `p` esta viva.
        let n = unsafe { ((*(*p).vt).Size)(p) };
        let d = (0..n)
            .filter_map(|i| com!(list, At_DisplayList, i).map(|d| (i, d)))
            .find(|(i, d)| display_group(*i, d) == group)
            .ok_or("Esa pantalla ya no está conectada")?
            .1;
        macro_rules! put {
            ($m:ident) => {{
                let x = com!(s, $m, d.raw()).ok_or("El driver no ofrece esta función")?;
                if get!(x, IsSupported) != Some(true) {
                    return Err("Esta pantalla no admite la función".into());
                }
                let p = x.raw();
                // SAFETY: `p` esta viva y la firma viene de las cabeceras oficiales.
                unsafe { ((*(*p).vt).SetEnabled)(p, on) }
            }};
        }
        let r = match name {
            "FreeSync" => put!(GetFreeSync),
            "Superresolución virtual (VSR)" => put!(GetVirtualSuperResolution),
            "Escalado por GPU" => put!(GetGPUScaling),
            "Escalado por enteros" => put!(GetIntegerScaling),
            _ => return Err(format!("«{name}» no se puede cambiar todavía")),
        };
        if r == 0 || r == 1 { Ok(()) } else { Err(format!("El driver rechazó el cambio (error {r})")) }
    }

    pub fn features(&self) -> Vec<Feature> {
        let mut out = Vec::new();
        self.graphics(&mut out);
        self.video(&mut out);
        self.displays(&mut out);
        self.tuning(&mut out);
        out
    }

    fn graphics(&self, out: &mut Vec<Feature>) {
        let Some(s) = com!(self.adlx, Get3DSettingsServices) else { return };
        let g = self.gpu.raw();
        let mut add = |name, supported: Option<bool>, enabled: Option<bool>, detail: String| {
            out.push(Feature { group: "Gráficos".into(), name, supported: supported == Some(true), enabled, detail, levels: vec![] })
        };
        macro_rules! toggle {
            ($name:literal, $x:expr, |$v:ident| $d:expr) => {
                match $x {
                    Some($v) => add($name, get!($v, IsSupported), get!($v, IsEnabled), $d),
                    None => add($name, None, None, String::new()),
                }
            };
        }
        let val = |label: &str, v: Option<i32>, unit: &str| v.map(|v| format!("{label} {v}{unit}")).unwrap_or_default();
        toggle!("Anti-Lag", com!(s, GetAntiLag, g), |_x| String::new());
        toggle!("Chill", com!(s, GetChill, g), |x| match (get!(x, GetMinFPS), get!(x, GetMaxFPS)) {
            (Some::<i32>(a), Some::<i32>(b)) => format!("{a}-{b} FPS"),
            _ => String::new(),
        });
        toggle!("Boost", com!(s, GetBoost, g), |x| val("Resolución mínima", get!(x, GetResolution), " %"));
        toggle!("Nitidez de imagen (RIS)", com!(s, GetImageSharpening, g), |x| val("Intensidad", get!(x, GetSharpness), " %"));
        toggle!("Super Resolution (RSR)", com!(s, GetRadeonSuperResolution), |x| val("Nitidez", get!(x, GetSharpness), " %"));
        toggle!(
            "Fluid Motion Frames (AFMF)",
            s.cast::<IADLX3DSettingsServices1>().and_then(|s| com!(s, GetAMDFluidMotionFrames)),
            |_x| String::new()
        );
        toggle!("Enhanced Sync", com!(s, GetEnhancedSync, g), |_x| String::new());
        toggle!("Límite de FPS (FRTC)", com!(s, GetFrameRateTargetControl, g), |x| val("", get!(x, GetFPS), " FPS").trim().into());
        if let Some(x) = com!(s, GetWaitForVerticalRefresh, g) {
            let d = match get!(x, GetMode) {
                Some(WFVR_ALWAYS_OFF) => "Siempre apagado",
                Some(WFVR_OFF_UNLESS_APP_SPECIFIES) => "Apagado salvo que lo pida el juego",
                Some(WFVR_ON_UNLESS_APP_SPECIFIES) => "Encendido salvo que lo pida el juego",
                Some(WFVR_ALWAYS_ON) => "Siempre encendido",
                _ => "",
            };
            add("Sincronización vertical", get!(x, IsSupported), None, d.into());
        }
        if let Some(x) = com!(s, GetAntiAliasing, g) {
            let d = match get!(x, GetMode) {
                Some(AA_MODE_USE_APP_SETTINGS) => "Usar ajustes del juego",
                Some(AA_MODE_ENHANCE_APP_SETTINGS) => "Mejorar ajustes del juego",
                Some(AA_MODE_OVERRIDE_APP_SETTINGS) => "Anular ajustes del juego",
                _ => "",
            };
            add("Antialiasing", get!(x, IsSupported), None, d.into());
        }
        toggle!("Antialiasing morfológico", com!(s, GetMorphologicalAntiAliasing, g), |_x| String::new());
        toggle!("Filtrado anisótropo", com!(s, GetAnisotropicFiltering, g), |x| get!(x, GetLevel).filter(|l: &i32| *l > 0).map(|l| format!("{l}x")).unwrap_or_default());
        if let Some(x) = com!(s, GetTessellation, g) {
            add("Teselación", get!(x, IsSupported), None, String::new());
        }
        if let Some(x) = com!(s, GetResetShaderCache, g) {
            add("Borrar caché de sombreadores", get!(x, IsSupported), None, String::new());
        }
        let s3 = s.cast::<IADLX3DSettingsServices3>();
        toggle!(
            "Nitidez en el escritorio",
            s.cast::<IADLX3DSettingsServices2>().and_then(|s| com!(s, GetImageSharpenDesktop, g)),
            |_x| String::new()
        );
        toggle!(
            "FSR forzado por el driver",
            s3.as_ref().and_then(|s| com!(s, GetFidelityFXSuperResolution, g)),
            |_x| String::new()
        );
        let level = |label, unit, value: Option<i32>, r: Option<ADLX_IntRange>| {
            let (value, r) = (value?, r?);
            // Un rango vacio no deja nada que elegir.
            (r.maxValue > r.minValue).then_some(Level { label, unit, value, min: r.minValue, max: r.maxValue, step: r.step.max(1) })
        };
        for f in out.iter_mut().filter(|f| f.group == "Gráficos" && f.supported) {
            f.levels = match f.name {
                "Chill" => com!(s, GetChill, g).map_or(vec![], |x| {
                    vec![
                        level("FPS mínimos", "FPS", get!(x, GetMinFPS), range!(x, GetFPSRange)),
                        level("FPS máximos", "FPS", get!(x, GetMaxFPS), range!(x, GetFPSRange)),
                    ]
                }),
                "Boost" => com!(s, GetBoost, g)
                    .map_or(vec![], |x| vec![level("Resolución mínima", "%", get!(x, GetResolution), range!(x, GetResolutionRange))]),
                "Nitidez de imagen (RIS)" => com!(s, GetImageSharpening, g)
                    .map_or(vec![], |x| vec![level("Intensidad", "%", get!(x, GetSharpness), range!(x, GetSharpnessRange))]),
                "Super Resolution (RSR)" => com!(s, GetRadeonSuperResolution)
                    .map_or(vec![], |x| vec![level("Nitidez", "%", get!(x, GetSharpness), range!(x, GetSharpnessRange))]),
                "Límite de FPS (FRTC)" => com!(s, GetFrameRateTargetControl, g)
                    .map_or(vec![], |x| vec![level("FPS máximos", "FPS", get!(x, GetFPS), range!(x, GetFPSRange))]),
                _ => vec![],
            }
            .into_iter()
            .flatten()
            .collect();
        }
    }

    fn video(&self, out: &mut Vec<Feature>) {
        let m = self.adlx.cast::<IADLXSystem2>().and_then(|s| com!(s, GetMultimediaServices));
        let g = self.gpu.raw();
        let mut add = |name, supported: Option<bool>, enabled| {
            out.push(Feature { group: "Vídeo".into(), name, supported: supported == Some(true), enabled, detail: String::new(), levels: vec![] })
        };
        match m.as_ref().and_then(|m| com!(m, GetVideoUpscale, g)) {
            Some(x) => add("Escalado de vídeo", get!(x, IsSupported), get!(x, IsEnabled)),
            None => add("Escalado de vídeo", None, None),
        }
        match m.as_ref().and_then(|m| com!(m, GetVideoSuperResolution, g)) {
            Some(x) => add("Superresolución de vídeo", get!(x, IsSupported), get!(x, IsEnabled)),
            None => add("Superresolución de vídeo", None, None),
        }
    }

    fn displays(&self, out: &mut Vec<Feature>) {
        let Some(s) = com!(self.adlx, GetDisplaysServices) else { return };
        let Some(list) = com!(s, GetDisplays) else { return };
        let p = list.raw();
        // SAFETY: `p` esta viva.
        let n = unsafe { ((*(*p).vt).Size)(p) };
        for i in 0..n {
            let Some(d) = com!(list, At_DisplayList, i) else { continue };
            let r = d.raw();
            let group = display_group(i, &d);
            let mut add = |name, supported: Option<bool>, enabled, detail: String| {
                out.push(Feature { group: group.clone(), name, supported: supported == Some(true), enabled, detail, levels: vec![] })
            };
            macro_rules! toggle {
                ($name:literal, $m:ident) => {
                    match com!(s, $m, r) {
                        Some(x) => add($name, get!(x, IsSupported), get!(x, IsEnabled), String::new()),
                        None => add($name, None, None, String::new()),
                    }
                };
            }
            toggle!("FreeSync", GetFreeSync);
            toggle!("Superresolución virtual (VSR)", GetVirtualSuperResolution);
            toggle!("Escalado por GPU", GetGPUScaling);
            toggle!("Escalado por enteros", GetIntegerScaling);
            toggle!("HDCP", GetHDCP);
            toggle!("Vari-Bright", GetVariBright);
            if let Some(x) = com!(s, GetScalingMode, r) {
                let d = match get!(x, GetMode) {
                    Some(PRESERVE_ASPECT_RATIO) => "Mantener proporción",
                    Some(FULL_PANEL) => "Pantalla completa",
                    Some(CENTERED) => "Centrado",
                    _ => "",
                };
                add("Modo de escalado", get!(x, IsSupported), None, d.into());
            }
            if let Some(x) = com!(s, GetColorDepth, r) {
                let d = match get!(x, GetValue) {
                    Some(BPC_6) => "6 bpc",
                    Some(BPC_8) => "8 bpc",
                    Some(BPC_10) => "10 bpc",
                    Some(BPC_12) => "12 bpc",
                    Some(BPC_14) => "14 bpc",
                    Some(BPC_16) => "16 bpc",
                    _ => "",
                };
                add("Profundidad de color", get!(x, IsSupported), None, d.into());
            }
            if let Some(x) = com!(s, GetPixelFormat, r) {
                let d = match get!(x, GetValue) {
                    Some(RGB_444_FULL) => "RGB 4:4:4 completo",
                    Some(YCBCR_444) => "YCbCr 4:4:4",
                    Some(YCBCR_422) => "YCbCr 4:2:2",
                    Some(RGB_444_LIMITED) => "RGB 4:4:4 limitado",
                    Some(YCBCR_420) => "YCbCr 4:2:0",
                    _ => "",
                };
                add("Formato de píxel", get!(x, IsSupported), None, d.into());
            }
            if let Some(x) = com!(s, GetCustomColor, r) {
                let d = match (get!(x, GetBrightness), get!(x, GetContrast), get!(x, GetSaturation)) {
                    (Some::<i32>(b), Some::<i32>(c), Some::<i32>(t)) => format!("Brillo {b}, contraste {c}, saturación {t}"),
                    _ => String::new(),
                };
                add("Color personalizado", get!(x, IsBrightnessSupported), None, d);
            }
            if let Some(x) = com!(s, GetCustomResolution, r) {
                add("Resoluciones personalizadas", get!(x, IsSupported), None, String::new());
            }
        }
    }

    fn tuning(&self, out: &mut Vec<Feature>) {
        let Some(s) = com!(self.adlx, GetGPUTuningServices) else { return };
        let g = self.gpu.raw();
        let mut add = |name, supported: Option<bool>, enabled, detail: String| {
            out.push(Feature { group: "Ajuste de GPU".into(), name, supported: supported == Some(true), enabled, detail, levels: vec![] })
        };
        let span = |label: &str, now: Option<i32>, r: Option<ADLX_IntRange>, unit: &str| match (now, r) {
            (Some(n), Some(r)) => format!("{label} {n}{unit} (de {} a {})", r.minValue, r.maxValue),
            _ => String::new(),
        };
        let factory: Option<bool> = get!(s, IsAtFactory, g);
        add(
            "Valores de fábrica",
            Some(factory.is_some()),
            None,
            match factory {
                Some(true) => "Sin modificar".into(),
                Some(false) => "Modificados".into(),
                None => String::new(),
            },
        );
        add("Ajuste automático", get!(s, IsSupportedAutoTuning, g), None, String::new());
        add("Perfiles predefinidos", get!(s, IsSupportedPresetTuning, g), None, String::new());
        let d = com!(s, GetManualGFXTuning, g)
            .and_then(|x| x.cast::<IADLXManualGraphicsTuning2>())
            .map(|x| {
                format!(
                    "{}, {}",
                    span("máx.", get!(x, GetGPUMaxFrequency), range!(x, GetGPUMaxFrequencyRange), " MHz"),
                    span("voltaje", get!(x, GetGPUVoltage), range!(x, GetGPUVoltageRange), " mV")
                )
            });
        add("Frecuencia y voltaje", get!(s, IsSupportedManualGFXTuning, g), None, d.unwrap_or_default());
        let d = com!(s, GetManualVRAMTuning, g)
            .and_then(|x| x.cast::<IADLXManualVRAMTuning2>())
            .map(|x| span("máx.", get!(x, GetMaxVRAMFrequency), range!(x, GetMaxVRAMFrequencyRange), " MHz"));
        add("Memoria de vídeo", get!(s, IsSupportedManualVRAMTuning, g), None, d.unwrap_or_default());
        let d = com!(s, GetManualFanTuning, g).and_then(|x| x.cast::<IADLXManualFanTuning>()).map(|x| {
            match get!(x, GetZeroRPMState) {
                Some(true) => "Zero RPM activado",
                Some(false) => "Zero RPM desactivado",
                None => "",
            }
        });
        add("Curva de ventilador", get!(s, IsSupportedManualFanTuning, g), None, d.unwrap_or_default().into());
        let d = com!(s, GetManualPowerTuning, g)
            .and_then(|x| x.cast::<IADLXManualPowerTuning>())
            .map(|x| span("", get!(x, GetPowerLimit), range!(x, GetPowerLimitRange), " %"));
        add("Límite de potencia", get!(s, IsSupportedManualPowerTuning, g), None, d.unwrap_or_default().trim().into());
        match s.cast::<IADLXGPUTuningServices1>().and_then(|s| com!(s, GetSmartAccessMemory, g)) {
            Some(x) => add("Smart Access Memory", get!(x, IsSupported), get!(x, IsEnabled), String::new()),
            None => add("Smart Access Memory", None, None, String::new()),
        }
    }
}

fn display_group(i: u32, d: &Com<IADLXDisplay>) -> String {
    let r = d.raw();
    let (mut w, mut h) = (0, 0);
    // SAFETY: `r` esta viva y los dos destinos son enteros validos.
    unsafe { ((*(*r).vt).NativeResolution)(r, &mut w, &mut h) };
    let hz: f64 = get!(d, RefreshRate).unwrap_or(0.0);
    let name = text!(d, Name).filter(|n| !n.is_empty()).unwrap_or_else(|| "Pantalla".into());
    format!("Pantalla {}: {name} ({w}x{h}, {hz:.0} Hz)", i + 1)
}

/// Necesitan una grafica AMD: `cargo test --release -- --ignored --test-threads=1`.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn reopens_many_times() {
        for _ in 0..40 {
            let g = Gpu::open().unwrap();
            assert!(!g.metrics().is_empty());
        }
    }

    #[test]
    #[ignore]
    fn reads_steadily() {
        let g = Gpu::open().unwrap();
        let n = g.features().len();
        for _ in 0..5000 {
            assert!(!g.metrics().is_empty());
            assert_eq!(g.features().len(), n);
        }
    }

    #[test]
    fn levels_stay_valid() {
        let l = Level { label: "", unit: "", value: 10, min: 10, max: 95, step: 10 };
        assert_eq!([-5, 14, 15, 94, 999].map(|v| l.snap(v)), [10, 10, 20, 90, 90]);
        let two = vec![Level { value: 40, ..l.clone() }, Level { value: 60, ..l }];
        let mut f = Feature { group: String::new(), name: "Chill", supported: true, enabled: Some(true), detail: String::new(), levels: two };
        f.apply(Change::Level(0, 80));
        assert_eq!([f.levels[0].value, f.levels[1].value], [80, 80]);
        f.apply(Change::Level(1, 30));
        assert_eq!([f.levels[0].value, f.levels[1].value], [30, 30]);
    }

    /// Cambia de verdad cada nivel y lo deja todo como estaba.
    #[test]
    #[ignore]
    fn levels_reach_the_driver() {
        let g = Gpu::open().unwrap();
        let graphics = || -> Vec<Feature> { g.features().into_iter().filter(|f| f.group == "Gráficos").collect() };
        let find = |name| graphics().into_iter().find(|f| f.name == name).unwrap();
        let before = graphics();
        let mut problems = vec![];
        for f in before.iter().filter(|f| !f.levels.is_empty()) {
            if let Err(e) = g.set(&f.group, f.name, Change::On(true)) {
                problems.push(format!("{} on: {e}", f.name));
            }
            for (i, l) in f.levels.iter().enumerate() {
                for want in [l.min, l.max, l.snap((l.min + l.max) / 2)] {
                    let done = g.set(&f.group, f.name, Change::Level(i, want));
                    let got = find(f.name).levels[i].value;
                    println!("{} / {} [{}-{} paso {}]: pido {want}, leo {got}", f.name, l.label, l.min, l.max, l.step);
                    if done.is_err() || got != want {
                        problems.push(format!("{} {want}: {done:?}, leido {got}", f.name));
                    }
                }
                if g.set(&f.group, f.name, Change::Level(i, l.max + 1)).is_ok() {
                    problems.push(format!("{}: acepto un valor fuera de limites", f.name));
                }
            }
            for (i, l) in f.levels.iter().enumerate().rev() {
                let _ = g.set(&f.group, f.name, Change::Level(i, l.value));
            }
            let _ = g.set(&f.group, f.name, Change::On(f.enabled == Some(true)));
        }
        // Activar una funcion puede apagar otra incompatible.
        for f in before.iter().filter(|f| f.writable()) {
            let _ = g.set(&f.group, f.name, Change::On(f.enabled == Some(true)));
        }
        for (a, b) in before.iter().zip(graphics()) {
            if (a.enabled, &a.levels) != (b.enabled, &b.levels) {
                problems.push(format!("sin restaurar {}: {:?} {:?} -> {:?} {:?}", a.name, a.enabled, a.levels, b.enabled, b.levels));
            }
        }
        assert!(problems.is_empty(), "{problems:#?}");
    }

    #[test]
    fn csv_rows_match_header() {
        let mut out = vec![];
        Metrics::default().write_csv(&mut out).unwrap();
        let row = String::from_utf8(out).unwrap();
        assert_eq!(row.trim_end().split(';').count(), CSV_HEADER.split(';').count());
    }
}
