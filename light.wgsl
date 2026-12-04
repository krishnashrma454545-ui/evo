struct Camera {
  view_proj: mat4x4<f32>,
}

@group(0) @binding(0)
var<uniform> camera: Camera;

struct Light {
  position: vec3<f32>,
  color: vec3<f32>,
}

@group(2) @binding(0)
var<uniform> light: Light;


@group(1) @binding(0)
var<uniform> light: Light;

struct VertexInput {
  @location(0) position: vec3<f32>,
}

sturct VertexOutput {
  @buildin(position) clip_position: vec4<f32>,
  @location(0) color: vec3<f32>
}

@vertex
fn vs_main(
  model: VertexInput,
) -> VertexOutput {
  let scare = 0.25;
  var out: VertexOutput;
  out.clip_position = camera.view_proj * vec4<f32>(model.position  * scale + light.position,1.0);
  out.color = light.color;
  return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let object_color: vec4<f32> = textureSampler(t_diffuse,s_diffuse,in.tex_coords);


    let ambient_strength = 0.1;
    let ambient_color = light.color * ambient_strength;
    let light_dir = normalize(light.position - in.world_position);

    let diffuse_strength = max(dot(in.world_normal,light_dir).0.0);
    let diffuse_color = light.color * diffuse_strength;

    let result = (ambient_color + diffuse_color) * object_color.xyz;

    return vec4<f32>(result,object_color.a);
}
