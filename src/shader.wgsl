struct CameraUniform {
    view_proj: mat4x4<f32>,
};


@group(0) @binding(0)
var<uniform> camera: CameraUniform;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
};

struct InstanceInput {
    @location(2) position: vec2<f32>,
    @location(3) color: vec3<f32>,
    @location(4) rotation: f32,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec3<f32>,
};

@vertex
fn vs_main(
    model: VertexInput,
    instance: InstanceInput,
) -> VertexOutput {
    let angle = instance.rotation;
    let c = cos(angle);
    let s = sin(angle);
    

    let rotated_position = vec3<f32>(
        model.position.x * c - model.position.z * s,
        model.position.y, 
        model.position.x * s + model.position.z * c
    );

    
    let world_position = vec4<f32>(
        rotated_position.x + instance.position.x,
        rotated_position.y, 
        rotated_position.z + instance.position.y,
        1.0
    );

    var out: VertexOutput;
   
    out.clip_position = camera.view_proj * world_position;
    out.color = instance.color; 
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(in.color, 1.0);
}