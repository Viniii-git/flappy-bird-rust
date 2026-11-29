use macroquad::prelude::*;

const SCREEN_W: f32 = 480.0;
const SCREEN_H: f32 = 800.0;
const GROUND_H: f32 = 92.0;
const BIRD_X: f32 = 118.0;
const BIRD_RADIUS: f32 = 18.0;
const PIPE_W: f32 = 74.0;
const PIPE_GAP: f32 = 190.0;
const PIPE_SPEED: f32 = 175.0;
const GRAVITY: f32 = 980.0;
const FLAP_VELOCITY: f32 = -360.0;

#[derive(Clone, Copy)]
struct Pipe {
    x: f32,
    gap_y: f32,
    scored: bool,
}

struct Game {
    bird_y: f32,
    bird_velocity: f32,
    pipes: Vec<Pipe>,
    score: u32,
    best: u32,
    started: bool,
    game_over: bool,
    spawn_timer: f32,
    ground_offset: f32,
}

impl Game {
    fn new() -> Self {
        Self {
            bird_y: SCREEN_H * 0.43,
            bird_velocity: 0.0,
            pipes: Vec::new(),
            score: 0,
            best: 0,
            started: false,
            game_over: false,
            spawn_timer: 0.0,
            ground_offset: 0.0,
        }
    }

    fn reset(&mut self) {
        self.bird_y = SCREEN_H * 0.43;
        self.bird_velocity = 0.0;
        self.pipes.clear();
        self.score = 0;
        self.started = false;
        self.game_over = false;
        self.spawn_timer = 0.0;
        self.ground_offset = 0.0;
    }

    fn flap(&mut self) {
        if self.game_over {
            self.reset();
        }
        self.started = true;
        self.bird_velocity = FLAP_VELOCITY;
    }

    fn spawn_pipe(&mut self) {
        let margin = 130.0;
        let min = margin + PIPE_GAP / 2.0;
        let max = SCREEN_H - GROUND_H - margin - PIPE_GAP / 2.0;
        self.pipes.push(Pipe {
            x: SCREEN_W + PIPE_W,
            gap_y: rand::gen_range(min, max),
            scored: false,
        });
    }

    fn update(&mut self, dt: f32) {
        self.ground_offset = (self.ground_offset + PIPE_SPEED * dt) % 48.0;
        if !self.started || self.game_over {
            return;
        }

        self.bird_velocity += GRAVITY * dt;
        self.bird_y += self.bird_velocity * dt;
        self.spawn_timer += dt;
        if self.spawn_timer > 1.55 {
            self.spawn_timer = 0.0;
            self.spawn_pipe();
        }

        for pipe in &mut self.pipes {
            pipe.x -= PIPE_SPEED * dt;
            if !pipe.scored && pipe.x + PIPE_W < BIRD_X {
                pipe.scored = true;
                self.score += 1;
                self.best = self.best.max(self.score);
            }
        }
        self.pipes.retain(|pipe| pipe.x > -PIPE_W - 10.0);

        let bird_rect = Rect::new(
            BIRD_X - BIRD_RADIUS,
            self.bird_y - BIRD_RADIUS,
            BIRD_RADIUS * 2.0,
            BIRD_RADIUS * 2.0,
        );
        if self.bird_y - BIRD_RADIUS < 0.0 || self.bird_y + BIRD_RADIUS > SCREEN_H - GROUND_H {
            self.game_over = true;
        }
        for pipe in &self.pipes {
            let top = Rect::new(pipe.x, 0.0, PIPE_W, pipe.gap_y - PIPE_GAP / 2.0);
            let bottom_y = pipe.gap_y + PIPE_GAP / 2.0;
            let bottom = Rect::new(pipe.x, bottom_y, PIPE_W, SCREEN_H - GROUND_H - bottom_y);
            if bird_rect.overlaps(&top) || bird_rect.overlaps(&bottom) {
                self.game_over = true;
            }
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Flappy Bird Rust".to_owned(),
        window_width: SCREEN_W as i32,
        window_height: SCREEN_H as i32,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    }
}

fn draw_background() {
    clear_background(Color::from_rgba(115, 202, 242, 255));
    draw_circle(395.0, 110.0, 52.0, Color::from_rgba(255, 227, 126, 255));
    for i in 0..5 {
        let x = 45.0 + i as f32 * 118.0;
        let y = 190.0 + (i % 2) as f32 * 58.0;
        draw_circle(x, y, 25.0, WHITE);
        draw_circle(x + 23.0, y + 4.0, 19.0, WHITE);
        draw_circle(x - 22.0, y + 6.0, 16.0, WHITE);
    }
}

fn draw_pipe(pipe: Pipe) {
    let top_h = pipe.gap_y - PIPE_GAP / 2.0;
    let bottom_y = pipe.gap_y + PIPE_GAP / 2.0;
    let green = Color::from_rgba(73, 190, 69, 255);
    let dark = Color::from_rgba(44, 142, 53, 255);
    draw_rectangle(pipe.x, 0.0, PIPE_W, top_h, green);
    draw_rectangle(pipe.x - 6.0, top_h - 26.0, PIPE_W + 12.0, 26.0, dark);
    draw_rectangle(
        pipe.x,
        bottom_y,
        PIPE_W,
        SCREEN_H - GROUND_H - bottom_y,
        green,
    );
    draw_rectangle(pipe.x - 6.0, bottom_y, PIPE_W + 12.0, 26.0, dark);
    draw_rectangle(
        pipe.x + 10.0,
        0.0,
        11.0,
        top_h,
        Color::from_rgba(130, 225, 111, 255),
    );
    draw_rectangle(
        pipe.x + 10.0,
        bottom_y + 26.0,
        11.0,
        SCREEN_H - GROUND_H - bottom_y,
        Color::from_rgba(130, 225, 111, 255),
    );
}

fn draw_bird(y: f32, velocity: f32) {
    let rotation = (velocity / 700.0).clamp(-0.35, 0.55);
    let wing_y = y + 4.0 + rotation * 6.0;
    draw_circle(BIRD_X, y, BIRD_RADIUS, Color::from_rgba(255, 216, 47, 255));
    draw_circle(
        BIRD_X - 7.0,
        wing_y,
        11.0,
        Color::from_rgba(247, 176, 34, 255),
    );
    draw_circle(BIRD_X + 8.0, y - 6.0, 7.0, WHITE);
    draw_circle(BIRD_X + 10.0, y - 6.0, 3.0, BLACK);
    draw_triangle(
        Vec2::new(BIRD_X + 17.0, y - 2.0),
        Vec2::new(BIRD_X + 34.0, y + 2.0),
        Vec2::new(BIRD_X + 17.0, y + 7.0),
        Color::from_rgba(242, 126, 42, 255),
    );
}

fn draw_ground(offset: f32) {
    draw_rectangle(
        0.0,
        SCREEN_H - GROUND_H,
        SCREEN_W,
        GROUND_H,
        Color::from_rgba(221, 190, 108, 255),
    );
    draw_rectangle(
        0.0,
        SCREEN_H - GROUND_H,
        SCREEN_W,
        13.0,
        Color::from_rgba(98, 196, 74, 255),
    );
    draw_rectangle(
        0.0,
        SCREEN_H - GROUND_H + 13.0,
        SCREEN_W,
        5.0,
        Color::from_rgba(63, 151, 56, 255),
    );
    for i in -1..12 {
        let x = i as f32 * 48.0 - offset;
        draw_rectangle(
            x,
            SCREEN_H - GROUND_H + 34.0,
            24.0,
            5.0,
            Color::from_rgba(196, 158, 82, 255),
        );
        draw_rectangle(
            x + 25.0,
            SCREEN_H - GROUND_H + 60.0,
            24.0,
            5.0,
            Color::from_rgba(196, 158, 82, 255),
        );
    }
}

fn draw_centered(text: &str, y: f32, size: u16, color: Color) {
    let dims = measure_text(text, None, size, 1.0);
    draw_text(text, (SCREEN_W - dims.width) / 2.0, y, size as f32, color);
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new();
    loop {
        let dt = get_frame_time().min(0.033);
        if is_mouse_button_pressed(MouseButton::Left)
            || is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::Enter)
        {
            game.flap();
        }
        if is_key_pressed(KeyCode::R) {
            game.reset();
        }
        game.update(dt);

        let scale = (screen_width() / SCREEN_W).min(screen_height() / SCREEN_H);
        let offset_x = (screen_width() - SCREEN_W * scale) / 2.0;
        let offset_y = (screen_height() - SCREEN_H * scale) / 2.0;
        set_camera(&Camera2D {
            zoom: vec2(2.0 / (SCREEN_W * scale), -2.0 / (SCREEN_H * scale)),
            target: vec2(SCREEN_W / 2.0, SCREEN_H / 2.0),
            offset: vec2(offset_x, offset_y),
            ..Default::default()
        });

        draw_background();
        for pipe in &game.pipes {
            draw_pipe(*pipe);
        }
        draw_ground(game.ground_offset);
        draw_bird(game.bird_y, game.bird_velocity);
        draw_centered(&game.score.to_string(), 86.0, 54, WHITE);

        if !game.started {
            draw_centered(
                "FLAPPY RUST",
                300.0,
                44,
                Color::from_rgba(255, 244, 192, 255),
            );
            draw_centered("Clique ou pressione ESPAÇO", 356.0, 21, WHITE);
            draw_centered("para começar", 384.0, 21, WHITE);
        } else if game.game_over {
            draw_rectangle(
                47.0,
                286.0,
                SCREEN_W - 94.0,
                184.0,
                Color::from_rgba(30, 63, 84, 235),
            );
            draw_centered(
                "FIM DE JOGO",
                334.0,
                34,
                Color::from_rgba(255, 231, 120, 255),
            );
            draw_centered(
                &format!("Pontuação: {}   Melhor: {}", game.score, game.best),
                378.0,
                20,
                WHITE,
            );
            draw_centered("Clique para tentar novamente", 423.0, 18, WHITE);
        }
        next_frame().await;
    }
}
