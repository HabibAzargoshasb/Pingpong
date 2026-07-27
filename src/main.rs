use macroquad::prelude::*;

mod paddle;
use paddle::{Controller, Paddle};

pub const WINDOW_W: f32 = 800.0;
pub const WINDOW_H: f32 = 600.0;
pub const PADDLE_W: f32 = 12.0;
pub const PADDLE_H: f32 = 80.0;
const BALL_SIZE: f32 = 12.0;
const PADDLE_OFFSET: f32 = 20.0;
pub const PADDLE_SPEED: f32 = 400.0;
const WIN_SCORE: u32 = 5;
const MAX_SPEED: f32 = 800.0;
const MAX_BOUNCE_ANGLE: f32 = 60.0;
const COUNTDOWN_DURATION: f32 = 3.0;
const MIN_PADLLE_HIEGHT: f32 = 20.0;

struct Ball {
    rect: Rect,
    vel: Vec2,
    texture: Texture2D,
    initial_speed: f32,
}

impl Ball {
    fn new(texture: Texture2D) -> Self {
        let initial_speed = 425.0;
        let angle = 45.0_f32.to_radians();
        Self {
            rect: Rect::new(
                WINDOW_W / 2.0 - BALL_SIZE / 2.0,
                WINDOW_H / 2.0 - BALL_SIZE / 2.0,
                BALL_SIZE,
                BALL_SIZE,
            ),
            vel: Vec2::new(initial_speed * angle.cos(), initial_speed * angle.sin()),
            texture,
            initial_speed,
        }
    }

    fn draw(&self) {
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

    fn update(&mut self, dt: f32) {
        self.rect.x += self.vel.x * dt;
        self.rect.y += self.vel.y * dt;

        if self.rect.y < 0.0 {
            self.rect.y = 0.0;
            self.vel.y = self.vel.y.abs();
        }
        if self.rect.y + self.rect.h > WINDOW_H {
            self.rect.y = WINDOW_H - self.rect.h;
            self.vel.y = -self.vel.y.abs();
        }
    }

    fn check_paddles(&mut self, left: &Paddle, right: &Paddle) {
        if self.rect.overlaps(&left.rect) {
            self.rect.x = left.rect.x + left.rect.w;
            self.bounce_angle(left, true);
        }
        if self.rect.overlaps(&right.rect) {
            self.rect.x = right.rect.x - self.rect.w;
            self.bounce_angle(right, false);
        }
    }

    fn increase_speed(&mut self) {
        let current_speed = self.vel.length();
        let new_speed = (current_speed * 1.1).min(MAX_SPEED);
        if new_speed > current_speed {
            self.vel = self.vel.normalize() * new_speed;
        }
    }

    fn reset(&mut self, x_dir: f32) {
        self.rect.x = WINDOW_W / 2.0 - BALL_SIZE / 2.0;
        self.rect.y = WINDOW_H / 2.0 - BALL_SIZE / 2.0;
        let angle = 45.0_f32.to_radians();
        self.vel = Vec2::new(
            x_dir * self.initial_speed * angle.cos(),
            self.initial_speed * angle.sin(),
        );
    }
    fn bounce_angle(&mut self, paddle: &Paddle, going_right: bool) {
        let ball_center = self.rect.y + self.rect.h / 2.0;
        let paddle_center = paddle.rect.y + paddle.rect.h / 2.0;
        let normalized = clamp(
            (ball_center - paddle_center) / (paddle.rect.h / 2.0),
            -1.0,
            1.0,
        );
        let angle = normalized * MAX_BOUNCE_ANGLE.to_radians();
        let speed = self.vel.length();
        let x_dir = if going_right { 1.0 } else { -1.0 };
        self.vel = Vec2::new(x_dir * speed * angle.cos(), speed * angle.sin());
    }
}

fn draw_centre_line() {
    let mut y = 10.0;
    while y < WINDOW_H {
        draw_line(WINDOW_W / 2.0, y, WINDOW_W / 2.0, y + 15.0, 2.0, DARKGRAY);
        y += 25.0;
    }
}

#[derive(PartialEq)]
enum ScoreEvent {
    None,
    LeftScored,
    RightScored,
}

struct Score {
    left: u32,
    right: u32,
}

impl Default for Score {
    fn default() -> Self {
        Self { left: 0, right: 0 }
    }
}

impl Score {
    fn draw(&self) {
        let text = format!("{}   {}", self.left, self.right);
        let dims = measure_text(&text, None, 48, 1.0);
        draw_text(&text, WINDOW_W / 2.0 - dims.width / 2.0, 48.0, 48.0, WHITE);
    }

    fn update(&mut self, ball: &Ball) -> ScoreEvent {
        let left_exit = ball.rect.x + ball.rect.w < 0.0;
        let right_exit = ball.rect.x > WINDOW_W;

        if left_exit {
            self.right += 1;
            ScoreEvent::RightScored
        } else if right_exit {
            self.left += 1;
            ScoreEvent::LeftScored
        } else {
            ScoreEvent::None
        }
    }
}

enum GameState {
    Countdown { timer: f32, last_display: i32 },
    Playing,
    GameOver,
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Pong".to_owned(),
        ..Conf::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let ball_texture = load_texture("assets/ball.png").await.unwrap();
    let paddle_texture = load_texture("assets/paddle.png").await.unwrap();

    let mut score = Score::default();
    let mut game_state = GameState::Countdown {
        timer: COUNTDOWN_DURATION,
        last_display: 4,
    };
    let mut winner = "";
    let mut ball = Ball::new(ball_texture);
    let mut left = Paddle::new(
        PADDLE_OFFSET,
        &paddle_texture,
        Controller::Human {
            up: KeyCode::W,
            down: KeyCode::S,
        },
    );
    let mut right = Paddle::new(
        WINDOW_W - PADDLE_W - PADDLE_OFFSET,
        &paddle_texture,
        Controller::Ai { speed: 300.0 },
    );

    loop {
        let dt = get_frame_time();

        match game_state {
            GameState::Countdown {
                timer,
                last_display,
            } => {
                clear_background(BLACK);
                draw_centre_line();

                left.draw();
                right.draw();
                ball.draw();
                score.draw();

                let new_timer = timer - dt;
                let display = (new_timer.ceil() as i32).max(0);

                if display != last_display && display > 0 {
                    let text = display.to_string();
                    let dims = measure_text(&text, None, 72, 1.0);
                    draw_text(
                        &text,
                        WINDOW_W / 2.0 - dims.width / 2.0,
                        WINDOW_H / 2.0 + 24.0,
                        72.0,
                        WHITE,
                    );
                } else if display == 0 {
                    let text = "GO!";
                    let dims = measure_text(text, None, 72, 1.0);
                    draw_text(
                        text,
                        WINDOW_W / 2.0 - dims.width / 2.0,
                        WINDOW_H / 2.0 + 24.0,
                        72.0,
                        GREEN,
                    );
                }
                if new_timer <= 0.0 {
                    game_state = GameState::Playing;
                } else {
                    game_state = GameState::Countdown {
                        timer: new_timer,
                        last_display: display,
                    };
                }
            }
            GameState::Playing => {
                clear_background(BLACK);
                draw_centre_line();

                left.update(dt, None);
                right.update(dt, Some(ball.rect.y + ball.rect.h / 2.0));
                ball.update(dt);
                ball.check_paddles(&left, &right);

                let event = score.update(&ball);
                if event != ScoreEvent::None {
                    ball.increase_speed();

                    match event {
                        ScoreEvent::LeftScored => {
                            ball.reset(1.0);
                            right.decreasing();
                        }
                        ScoreEvent::RightScored => {
                            ball.reset(-1.0);
                            left.decreasing();
                        }
                        _ => {}
                    }

                    if score.left >= WIN_SCORE {
                        winner = "Left player wins!";
                        game_state = GameState::GameOver;
                    } else if score.right >= WIN_SCORE {
                        winner = "Right player wins!";
                        game_state = GameState::GameOver;
                    } else {
                        game_state = GameState::Countdown {
                            timer: COUNTDOWN_DURATION,
                            last_display: 4,
                        };
                    }
                }

                left.draw();
                right.draw();
                ball.draw();
                score.draw();
            }
            GameState::GameOver => {
                let dims = measure_text(winner, None, 48, 1.0);
                draw_text(
                    winner,
                    WINDOW_W / 2.0 - dims.width / 2.0,
                    WINDOW_H / 2.0,
                    48.0,
                    WHITE,
                );

                let hint = "Press R to restart";
                let hdims = measure_text(hint, None, 24, 1.0);
                draw_text(
                    hint,
                    WINDOW_W / 2.0 - hdims.width / 2.0,
                    WINDOW_H / 2.0 + 40.0,
                    24.0,
                    GRAY,
                );

                if is_key_pressed(KeyCode::R) {
                    score = Score::default();
                    ball.reset(1.0);
                    left = Paddle::new(
                        PADDLE_OFFSET,
                        &paddle_texture,
                        Controller::Human {
                            up: KeyCode::W,
                            down: KeyCode::S,
                        },
                    );
                    right = Paddle::new(
                        WINDOW_W - PADDLE_OFFSET - PADDLE_W,
                        &paddle_texture,
                        Controller::Ai { speed: 300.0 },
                    );
                    game_state = GameState::Countdown {
                        timer: COUNTDOWN_DURATION,
                        last_display: 4,
                    };
                }
            }
        }

        next_frame().await;
    }
}
