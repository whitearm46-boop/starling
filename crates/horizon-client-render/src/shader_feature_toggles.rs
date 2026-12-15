//! Toggles em runtime para ativar/desativar cada efeito gráfico sem recompilar o APK,
//! pré-configurados com os vencedores dos benchmarks na Mali-G52 MC2.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShaderFeatureToggles {
    pub colored_lighting: bool,
    pub alpha255_emission: bool,
    pub bitgrid_dynamic_lights: bool,
    pub directional_shadow_dot_ao: bool,
    pub water_fresnel_gerstner: bool,
    pub post_aces_kawase_sharpen_vig: bool,
    pub ssao_4tap: bool,
    pub atmosphere_fast_rayleigh_mie: bool,
    pub materials_fast_pbr_sss_rim: bool,
    pub binary_shader_cache: bool,
    pub gpu_extension_autobench: bool,
}

impl Default for ShaderFeatureToggles {
    fn default() -> Self {
        Self {
            colored_lighting: true,
            alpha255_emission: true,
            bitgrid_dynamic_lights: true,
            directional_shadow_dot_ao: true,
            water_fresnel_gerstner: true,
            post_aces_kawase_sharpen_vig: true,
            ssao_4tap: true,
            atmosphere_fast_rayleigh_mie: true,
            materials_fast_pbr_sss_rim: true,
            binary_shader_cache: true,
            gpu_extension_autobench: true,
        }
    }
}
