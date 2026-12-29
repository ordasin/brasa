//! Lectura de la grafica: identidad, inventario de funciones y metricas. No cambia nada.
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

/// Una funcion de Adrenalin tal y como la ve el driver en este equipo.
#[derive(Clone)]
pub struct Feature {
    pub group: String,
    pub name: &'static str,
    pub supported: bool,
    /// `None` cuando la funcion no es un interruptor.
    pub enabled: Option<bool>,
    pub detail: String,
}

impl Feature {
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

    /// Enciende o apaga una funcion de grafica o de pantalla. Es la unica escritura que hace la aplicacion.
    pub fn set(&self, group: &str, name: &str, on: bool) -> Result<(), String> {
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
            out.push(Feature { group: "Gráficos".into(), name, supported: supported == Some(true), enabled, detail })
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
    }

    fn video(&self, out: &mut Vec<Feature>) {
        let m = self.adlx.cast::<IADLXSystem2>().and_then(|s| com!(s, GetMultimediaServices));
        let g = self.gpu.raw();
        let mut add = |name, supported: Option<bool>, enabled| {
            out.push(Feature { group: "Vídeo".into(), name, supported: supported == Some(true), enabled, detail: String::new() })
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
                out.push(Feature { group: group.clone(), name, supported: supported == Some(true), enabled, detail })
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
            out.push(Feature { group: "Ajuste de GPU".into(), name, supported: supported == Some(true), enabled, detail })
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
    fn csv_rows_match_header() {
        let mut out = vec![];
        Metrics::default().write_csv(&mut out).unwrap();
        let row = String::from_utf8(out).unwrap();
        assert_eq!(row.trim_end().split(';').count(), CSV_HEADER.split(';').count());
    }
}
