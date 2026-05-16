#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CameraUniformData {
    pub view_proj: [[f32; 4]; 4],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CameraMode {
    Fly,
    Orbit,
}
pub struct Camera {
    pub eye: glam::Vec3,
    pub target: glam::Vec3,
    pub up: glam::Vec3,
    pub aspect: f32,
    pub fovy: f32,
    pub znear: f32,
    pub zfar: f32,
    pub mode: CameraMode,
}

impl Camera {
    pub fn build_view_projection_matrix(&self) -> glam::Mat4 {
        let view = glam::Mat4::look_at_rh(self.eye, self.target, self.up);

        let proj =
            glam::Mat4::perspective_rh(self.fovy.to_radians(), self.aspect, self.znear, self.zfar);

        proj * view
    }
    pub fn update_position(&mut self, controller: &CameraController, dt: f32) {
        let sensitivity = 0.003;
        let mouse_x = controller.mouse_delta.0 * sensitivity;
        let mouse_y = controller.mouse_delta.1 * sensitivity;

        match self.mode {
            CameraMode::Fly => {
                let forward = self.target - self.eye;
                let radius = forward.length();

                let mut yaw = forward.z.atan2(forward.x);
                let xz_len = (forward.x * forward.x + forward.z * forward.z).sqrt();
                let mut pitch = forward.y.atan2(xz_len);

                yaw += mouse_x;
                pitch -= mouse_y;

                let max_pitch = 85.0f32.to_radians();
                pitch = pitch.clamp(-max_pitch, max_pitch);

                let look_dir = glam::vec3(
                    pitch.cos() * yaw.cos(),
                    pitch.sin(),
                    pitch.cos() * yaw.sin(),
                )
                .normalize();

                self.target = self.eye + look_dir * radius;

                let forward_move = glam::vec3(yaw.cos(), 0.0, yaw.sin()).normalize_or_zero();
                let right_move = forward_move.cross(self.up).normalize_or_zero();

                let mut move_vector = glam::Vec3::ZERO;
                if controller.move_forward {
                    move_vector += forward_move;
                }
                if controller.move_backward {
                    move_vector -= forward_move;
                }
                if controller.move_left {
                    move_vector -= right_move;
                }
                if controller.move_right {
                    move_vector += right_move;
                }

                if move_vector != glam::Vec3::ZERO {
                    let displacement = move_vector.normalize() * controller.speed * dt;
                    self.eye += displacement;
                    self.target += displacement;
                }
            }
            CameraMode::Orbit => {
                let to_camera = self.eye - self.target;
                let mut radius = to_camera.length();

                let mut yaw = to_camera.z.atan2(to_camera.x);
                let xz_len = (to_camera.x * to_camera.x + to_camera.z * to_camera.z).sqrt();
                let mut pitch = to_camera.y.atan2(xz_len);

                if controller.move_forward {
                    radius -= controller.speed * dt;
                }
                if controller.move_backward {
                    radius += controller.speed * dt;
                }
                radius = radius.max(0.01);

                yaw += mouse_x;
                pitch += mouse_y;

                let max_pitch = 85.0f32.to_radians();
                pitch = pitch.clamp(-max_pitch, max_pitch);

                self.eye.x = self.target.x + radius * pitch.cos() * yaw.cos();
                self.eye.y = self.target.y + radius * pitch.sin();
                self.eye.z = self.target.z + radius * pitch.cos() * yaw.sin();
            }
        }
    }
}

#[derive(Default)]
pub struct CameraController {
    pub move_forward: bool,
    pub move_backward: bool,
    pub move_left: bool,
    pub move_right: bool,
    pub speed: f32,

    pub mouse_delta: (f32, f32),
    pub is_looking: bool,
}

impl CameraController {
    pub fn new(speed: f32) -> Self {
        Self {
            speed,
            ..Default::default()
        }
    }
}
