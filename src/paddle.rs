use crate::{MIN_PADLLE_HIEGHT, PADDLE_H, PADDLE_SPEED, PADDLE_W, WINDOW_H};
use macroquad::prelude::*;

const AI_DEAD_ZONE: f32 = 6.0;

pub enum Controller {
    Human { up: KeyCode, down: KeyCode },
    Ai { speed: f32 },
}

pub struct Paddle<'a> {
    pub rect: Rect,
    pub texture: &'a Texture2D,
    pub controller: Controller,
    pub org_hiegth: f32,
}

impl<'a> Paddle<'a> {
    pub fn new(x: f32, texture: &'a Texture2D, controller: Controller) -> Self {
        Self {
            rect: Rect::new(x, WINDOW_H / 2.0 - PADDLE_H / 2.0, PADDLE_W, PADDLE_H),
            texture,
            controller,
            org_hiegth: PADDLE_H,
        }
    }

    pub fn draw(&self) {
        draw_texture_ex(
            &self.texture,
            self.rect.x,
            self.rect.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(Vec2::new(self.rect.w, self.rect.h)),
                ..Default::default()
            },
        );
    }

    pub fn update(&mut self, dt: f32, ball_y: Option<f32>) {
        match self.controller {
            Controller::Human { up, down } => {
                if is_key_down(down) {
                    self.rect.y += PADDLE_SPEED * dt;
                }
                if is_key_down(up) {
                    self.rect.y -= PADDLE_SPEED * dt;
                }
            }
            Controller::Ai { speed } => {
                if let Some(target_y) = ball_y {
                    let center = self.rect.y + self.rect.h / 2.0;
                    let diff = target_y - center;
                    if diff.abs() > AI_DEAD_ZONE {
                        self.rect.y += diff.signum() * speed * dt;
                    }
                }
            }
        }
        self.rect.y = clamp(self.rect.y, 0.0, WINDOW_H - self.rect.h);
    }

    pub fn decreasing(&mut self) {
        let new_h = (self.rect.h * 0.8).max(MIN_PADLLE_HIEGHT);
        let diff = self.rect.h - new_h;
        self.rect.y += diff / 2.0;
        self.rect.h = new_h;
    }
}
