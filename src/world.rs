use crate::robot::*;
pub struct GameWorld {
    pub roboter: Vec<Robot>,
}

impl GameWorld {
    pub fn new() -> Self {
        Self {
            roboter: vec![
                Robot {
                    id: 1,
                    x: -0.4,
                    y: 0.2,
                    vx: 0.6,
                    vy: 0.4,
                    radius: 0.05,
                    rotation: 0.0,
                },
                Robot {
                    id: 2,
                    x: 0.4,
                    y: -0.3,
                    vx: -0.4,
                    vy: 0.7,
                    radius: 0.05,
                    rotation: 0.0,
                },
                Robot {
                    id: 3,
                    x: 0.8,
                    y: -0.3,
                    vx: -0.4,
                    vy: 0.7,
                    radius: 0.05,
                    rotation: 0.0,
                },
                Robot {
                    id: 4,
                    x: 0.4,
                    y: -0.8,
                    vx: -0.4,
                    vy: 0.7,
                    radius: 0.05,
                    rotation: 0.0,
                },
                Robot {
                    id: 5,
                    x: 0.9,
                    y: -0.4,
                    vx: -0.4,
                    vy: 0.7,
                    radius: 0.05,
                    rotation: 0.0,
                },
                Robot {
                    id: 6,
                    x: 0.4,
                    y: 0.3,
                    vx: -0.4,
                    vy: 0.7,
                    radius: 0.05,
                    rotation: 0.0,
                },
                Robot {
                    id: 7,
                    x: 0.1,
                    y: -0.1,
                    vx: -0.4,
                    vy: 0.7,
                    radius: 0.05,
                    rotation: 0.0,
                },
            ],
        }
    }

    pub fn update(&mut self, dt: f32) {
        for robot in &mut self.roboter {
            robot.x += robot.vx * dt;
            robot.y += robot.vy * dt;

            robot.rotation = robot.vy.atan2(robot.vx) - std::f32::consts::FRAC_PI_2;

            if robot.x < -0.9 || robot.x > 0.9 {
                robot.vx *= -1.0;
            }
            if robot.y < -0.9 || robot.y > 0.9 {
                robot.vy *= -1.0;
            }
        }
        for i in 0..self.roboter.len() {
            for j in (i + 1)..self.roboter.len() {
                let r1 = &self.roboter[i];
                let r2 = &self.roboter[j];

                let dx = r2.x - r1.x;
                let dy = r2.y - r1.y;
                let distance = (dx * dx + dy * dy).sqrt();
                let min_distance = r1.radius + r2.radius;

                if distance < min_distance {
                    let overlap = min_distance - distance;
                    let nx = dx / distance;
                    let ny = dy / distance;

                    self.roboter[i].x -= nx * overlap * 0.5;
                    self.roboter[i].y -= ny * overlap * 0.5;

                    let kx = self.roboter[i].vx - self.roboter[j].vx;
                    let ky = self.roboter[i].vy - self.roboter[j].vy;
                    let p = nx * kx + ny * ky;

                    if p > 0.0 {
                        self.roboter[i].vx -= nx * p;
                        self.roboter[i].vy -= ny * p;
                        self.roboter[j].vx += nx * p;
                        self.roboter[j].vy += ny * p;
                    }
                }
            }
        }
    }
}
