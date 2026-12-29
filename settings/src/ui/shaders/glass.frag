#version 330 core
in vec2 v_uv;
out vec4 frag_color;

uniform vec2 u_size;
uniform vec2 u_offset = vec2(0.0);
uniform float u_padding = 10.0;
uniform float u_radius = 0.0;
uniform float u_bevel = 2.5;
uniform float u_fresnel = 0.46;
uniform float u_specular = 0.28;
uniform float u_shadow = 0.20;
uniform vec3  u_tint = vec3(1.0);
uniform float u_body_opacity = 0.045;
uniform vec2  u_light = vec2(-0.64, 0.77);
uniform float u_fresnel_power = 4.0;
uniform float u_shadow_blur = 4.1;
uniform vec2  u_shadow_offset = vec2(0.0, -2.6);

float box_distance(vec2 p, vec2 half_size, float r) {
    vec2 q = abs(p) - (half_size - r);
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

vec2 outward(vec2 p, vec2 half_size, float r) {
    vec2 q = abs(p) - (half_size - r);
    vec2 corner = max(q, 0.0);
    if (dot(corner, corner) > 1e-8) return sign(p) * normalize(corner);
    return sign(p) * (q.x > q.y ? vec2(1, 0) : vec2(0, 1));
}

float bell(float x) { return exp(-x * x); }

void main() {
    vec2 canvas = (v_uv - 0.5) * u_size;
    vec2 p = canvas - vec2(u_offset.x, -u_offset.y);
    vec2 b = max(0.5 * u_size - u_padding, vec2(0.5));
    float r = clamp(u_radius, 0.0, min(b.x, b.y));
    float d = box_distance(p, b, r);
    float px = max(length(vec2(dFdx(d), dFdy(d))), 0.0001);
    float cover = 1.0 - smoothstep(-0.55 * px, 0.55 * px, d);
    float inset = max(-d, 0.0);

    float sd = box_distance(p - u_shadow_offset, b, r);
    float soft = bell(max(sd, 0.0) / max(u_shadow_blur, px));
    float contact = bell(max(d, 0.0) / max(1.25, px));
    float fade = smoothstep(0.55 * px, 2.0 * px, min(
        0.5 * u_size.x - abs(canvas.x), 0.5 * u_size.y - abs(canvas.y)));
    float shadow = clamp(u_shadow * (0.77 * soft + 0.23 * contact), 0.0, 1.0) * fade;

    float bevel = clamp(u_bevel, px, max(px, min(b.x, b.y)));
    float t = clamp(inset / bevel, 0.0, 1.0);
    float slope = 1.0 - t;
    float nz = sqrt(max(0.0, 1.0 - slope * slope));
    float fresnel = pow(1.0 - nz, max(0.1, u_fresnel_power));
    float grazing = bell(inset / max(0.70 * px, 0.135 * bevel));

    vec2 n = outward(p, b, r);
    vec2 L = u_light / max(length(u_light), 0.0001);
    vec2 reflected = normalize(n + 0.65 * p / b + vec2(0.00001));
    float facing = clamp(dot(reflected, L), -1.0, 1.0);
    float key = smoothstep(0.20, 1.0, facing);
    float bounce = smoothstep(0.34, 1.0, -facing);
    float environment = 0.12 + 0.87 * key + 0.71 * bounce;
    float rim = u_fresnel * environment * (0.75 * grazing + 0.25 * fresnel);

    float width = max(0.56 * px, 0.115 * bevel);
    float glint = bell((inset - 0.22 * bevel) / width);
    float caustic = bell((inset - 0.66 * bevel) / (width * 1.8));
    float spec = u_specular * (glint * (key * key + 0.38 * bounce)
                            + caustic * (0.26 * bounce * bounce + 0.050 * key));
    float streak = bell((inset - 0.36 * bevel) / (width * 1.8));
    float shine = clamp(rim + spec + u_specular * 0.23 * streak * pow(key, 5.0), 0.0, 1.0);
    float body = clamp(u_body_opacity * (1.0 + 0.38 * p.y / b.y), 0.0, 1.0);
    vec3 rgb = mix(clamp(u_tint, 0.0, 1.0) * body, vec3(1.0), shine);
    float opacity = body + (1.0 - body) * shine;

    frag_color = vec4(rgb * cover, opacity * cover + shadow * (1.0 - cover));
}
