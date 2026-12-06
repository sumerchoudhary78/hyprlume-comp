#version 100

//_DEFINES_

#if defined(EXTERNAL)
#extension GL_OES_EGL_image_external : require
#endif

precision highp float;
#if defined(EXTERNAL)
uniform samplerExternalOES tex;
#else
uniform sampler2D tex;
#endif

uniform float alpha;
varying vec2 v_coords;

#if defined(DEBUG_FLAGS)
uniform float tint;
#endif

uniform float niri_scale;

uniform vec2 geo_size;
uniform vec4 corner_radius;
uniform mat3 input_to_geo;

float niri_rounding_alpha(vec2 coords, vec2 size, vec4 corner_radius);
vec4 postprocess(vec4 color);

// Signed distance to a rounded rectangle centered at `half_size`.
float rounded_box_sdf(vec2 p, vec2 half_size, vec4 r) {
    float rad = (p.x > 0.0) ? ((p.y > 0.0) ? r.z : r.y) : ((p.y > 0.0) ? r.w : r.x);
    vec2 q = abs(p) - half_size + rad;
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - rad;
}

void main() {
    vec3 coords_geo = input_to_geo * vec3(v_coords, 1.0);
    vec2 local_px = coords_geo.xy * geo_size;

    // Sample the texture with optical Liquid Glass bevel refraction + subtle
    // Cauchy chromatic dispersion when inside a rounded glass surface.
    vec4 color = texture2D(tex, v_coords);

    bool inside = coords_geo.x >= 0.0 && coords_geo.x <= 1.0 &&
                  coords_geo.y >= 0.0 && coords_geo.y <= 1.0;

    if (inside && geo_size.x > 24.0 && geo_size.y > 24.0) {
        vec2 half_size = geo_size * 0.5;
        vec2 centered = local_px - half_size;
        float sdf = rounded_box_sdf(centered, half_size, corner_radius);

        // Bevel width scales smoothly with panel thickness (10px..24px).
        float bevel = clamp(min(geo_size.x, geo_size.y) * 0.18, 10.0, 24.0);

        if (sdf < 0.0 && -sdf < bevel) {
            // Finite-difference inward normal of the rounded-box SDF.
            float eps = 1.0;
            float gx = rounded_box_sdf(centered + vec2(eps, 0.0), half_size, corner_radius) - sdf;
            float gy = rounded_box_sdf(centered + vec2(0.0, eps), half_size, corner_radius) - sdf;
            vec2 grad = normalize(vec2(gx, gy) + vec2(1e-5));

            // Convex squircle lens curve along the bevel: 0 at outer rim, 1 at flat interior.
            float x = clamp(-sdf / bevel, 0.0, 1.0);
            float edge = 1.0 - x;
            float slope = edge * edge * edge;

            // Snell-inspired UV bending along the curved bevel + subtle Cauchy RGB split.
            vec2 safe_size = max(geo_size, vec2(1.0));
            vec2 refract_uv = grad * (slope * 6.5) / safe_size;
            vec2 disp_uv = grad * (slope * 1.1) / safe_size;

            float r_ch = texture2D(tex, v_coords - refract_uv - disp_uv).r;
            vec4 g_sample = texture2D(tex, v_coords - refract_uv);
            float b_ch = texture2D(tex, v_coords - refract_uv + disp_uv).b;
            color = vec4(r_ch, g_sample.g, b_ch, g_sample.a);

            // Directional top-left Schlick Fresnel caustic gleam + soft bottom-right internal bounce.
            vec3 normal_3d = normalize(vec3(grad * slope * 2.2, 1.0));
            vec3 light_dir = normalize(vec3(-0.55, -0.75, 0.36));
            float fresnel = pow(edge, 3.0);
            float top_gleam = max(dot(normal_3d, light_dir), 0.0) * fresnel * 0.24;
            float bounce_gleam = max(dot(normal_3d, -light_dir), 0.0) * fresnel * 0.07;
            color.rgb += vec3(0.98, 0.96, 0.92) * top_gleam + color.rgb * bounce_gleam;
        }
    }

#if defined(NO_ALPHA)
    color = vec4(color.rgb, 1.0);
#endif

    color = postprocess(color);

    if (!inside) {
        // Clip outside geometry.
        color = vec4(0.0);
    } else {
        // Apply corner rounding inside geometry.
        color = color * niri_rounding_alpha(local_px, geo_size, corner_radius);
    }

    // Apply final alpha and tint.
    color = color * alpha;

#if defined(DEBUG_FLAGS)
    if (tint == 1.0)
        color = vec4(0.0, 0.2, 0.0, 0.2) + color * 0.8;
#endif

    gl_FragColor = color;
}
