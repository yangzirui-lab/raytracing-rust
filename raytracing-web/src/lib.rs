use raytracing_core::*;
use std::collections::HashSet;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData, KeyboardEvent};
use yew::prelude::*;

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    // 移除或注释掉这行
    console_log::init_with_level(log::Level::Info).unwrap();

    yew::Renderer::<App>::new().render();
}

#[function_component]
fn App() -> Html {
    let rendering = use_state(|| false);
    let canvas_ref = use_node_ref();

    // 相机位置状态
    let camera_pos = use_state(|| Point3::new(13., 2., 3.));
    let camera_look_at = use_state(|| Point3::new(0., 0., 0.));

    // 按下的键集合
    let pressed_keys = use_state(|| HashSet::<String>::new());

    // 是否已经渲染过一次（用于控制自动渲染）
    let has_rendered_once = use_state(|| false);

    // 渲染场景的函数
    let render_scene = {
        let rendering = rendering.clone();
        let canvas_ref = canvas_ref.clone();
        let camera_pos = camera_pos.clone();
        let camera_look_at = camera_look_at.clone();
        let has_rendered_once = has_rendered_once.clone();

        Callback::from(move |_| {
            if *rendering {
                return; // 如果正在渲染，不重复触发
            }

            rendering.set(true);
            has_rendered_once.set(true);

            // 创建场景
            let mut world = HittableList::new();
            let material_ground = Arc::new(Lambertian::new(Color3::new_from_rgb(0.5, 0.5, 0.5)));
            world.add(Arc::new(Sphere::new(
                Point3::new(0., -1000., 0.),
                1000.,
                material_ground,
            )));

            // 添加一些球体
            let material1 = Arc::new(Dielectric::new(1.5));
            world.add(Arc::new(Sphere::new(
                Point3::new(0., 1., 0.),
                1.0,
                material1,
            )));

            let material2 = Arc::new(Lambertian::new(Color3::new_from_rgb(0.4, 0.2, 0.1)));
            world.add(Arc::new(Sphere::new(
                Point3::new(-4., 1., 0.),
                1.0,
                material2,
            )));

            let material3 = Arc::new(Metal::new(Color3::new_from_rgb(0.7, 0.6, 0.5), 0.0));
            world.add(Arc::new(Sphere::new(
                Point3::new(4., 1., 0.),
                1.0,
                material3,
            )));

            // 创建相机（使用当前状态中的位置）
            let camera = Camera::new()
                .with_aspect_ratio(16.0 / 9.0)
                .with_image_width(400)
                .with_samples_per_pixel(10)
                .with_max_depth(10)
                .with_vfov(20.0)
                .with_look_from(*camera_pos)
                .with_look_at(*camera_look_at)
                .with_vup(Vec3::from(0., 1., 0.));

            // 异步渲染
            let canvas_ref_clone = canvas_ref.clone();
            let rendering_clone = rendering.clone();

            wasm_bindgen_futures::spawn_local(async move {
                let rgb_buffer = camera.render_to_buffer(&world);

                // 绘制到 Canvas
                if let Some(canvas) = canvas_ref_clone.cast::<HtmlCanvasElement>() {
                    let ctx = canvas
                        .get_context("2d")
                        .unwrap()
                        .unwrap()
                        .dyn_into::<CanvasRenderingContext2d>()
                        .unwrap();

                    let width = camera.image_width() as u32;
                    let height = camera.image_height() as u32;
                    canvas.set_width(width);
                    canvas.set_height(height);

                    // 将 RGB 转换为 RGBA (Canvas 需要 RGBA 格式)
                    let mut rgba_buffer = Vec::with_capacity((width * height * 4) as usize);
                    for chunk in rgb_buffer.chunks(3) {
                        if chunk.len() == 3 {
                            rgba_buffer.push(chunk[0]); // R
                            rgba_buffer.push(chunk[1]); // G
                            rgba_buffer.push(chunk[2]); // B
                            rgba_buffer.push(255); // A (完全不透明)
                        }
                    }

                    let image_data = ImageData::new_with_u8_clamped_array_and_sh(
                        wasm_bindgen::Clamped(&rgba_buffer),
                        width,
                        height,
                    )
                    .unwrap();

                    ctx.put_image_data(&image_data, 0.0, 0.0).unwrap();
                }

                rendering_clone.set(false);
            });
        })
    };

    // 为按钮克隆 render_scene
    let render_scene_for_button = render_scene.clone();

    // 键盘事件处理和相机移动更新
    {
        let pressed_keys = pressed_keys.clone();
        let rendering = rendering.clone();
        let camera_pos = camera_pos.clone();
        let camera_look_at = camera_look_at.clone();

        use_effect(move || {
            let window = web_sys::window().unwrap();
            let pressed_keys_clone = pressed_keys.clone();
            let rendering_clone = rendering.clone();

            // keydown 事件处理
            let keydown_handler = Closure::wrap(Box::new(move |e: KeyboardEvent| {
                if *rendering_clone {
                    return; // 渲染时不响应
                }

                let key = e.key();
                let mut keys = (*pressed_keys_clone).clone();
                keys.insert(key);
                pressed_keys_clone.set(keys);
            }) as Box<dyn FnMut(KeyboardEvent)>);

            window
                .add_event_listener_with_callback(
                    "keydown",
                    keydown_handler.as_ref().unchecked_ref(),
                )
                .unwrap();

            // keyup 事件处理
            let pressed_keys_clone2 = pressed_keys.clone();
            let rendering_clone2 = rendering.clone();
            let keyup_handler = Closure::wrap(Box::new(move |e: KeyboardEvent| {
                if *rendering_clone2 {
                    return; // 渲染时不响应
                }

                let key = e.key();
                let mut keys = (*pressed_keys_clone2).clone();
                keys.remove(&key);
                pressed_keys_clone2.set(keys);
            }) as Box<dyn FnMut(KeyboardEvent)>);

            window
                .add_event_listener_with_callback("keyup", keyup_handler.as_ref().unchecked_ref())
                .unwrap();

            // 定时器持续更新相机位置
            let pressed_keys_clone3 = pressed_keys.clone();
            let camera_pos_clone = camera_pos.clone();
            let camera_look_at_clone = camera_look_at.clone();
            let rendering_clone3 = rendering.clone();
            let render_scene_clone = render_scene.clone();
            let has_rendered_once_clone = has_rendered_once.clone();

            let closure = Closure::wrap(Box::new(move || {
                if *rendering_clone3 {
                    return; // 渲染时不更新
                }

                let keys = (*pressed_keys_clone3).clone();
                if keys.is_empty() {
                    return;
                }

                // 计算相机方向向量
                let look_from = *camera_pos_clone;
                let look_at = *camera_look_at_clone;
                let vup = Vec3::from(0., 1., 0.);

                // 计算相机的局部坐标系
                let forward = Vec3::unit_vector(&(*look_from - *look_at));
                let right = Vec3::unit_vector(&Vec3::cross(&vup, &forward));

                // 移动速度
                let move_speed = 0.5;
                let mut move_delta = Vec3::new();

                // 根据按下的键计算移动方向
                for key in keys.iter() {
                    match key.as_str() {
                        "w" | "W" => {
                            // 向前移动（朝向look_at的反方向，即-forward）
                            move_delta = move_delta + (-forward) * move_speed;
                        }
                        "s" | "S" => {
                            // 向后移动
                            move_delta = move_delta + forward * move_speed;
                        }
                        "a" | "A" => {
                            // 向左移动
                            move_delta = move_delta + (-right) * move_speed;
                        }
                        "d" | "D" => {
                            // 向右移动
                            move_delta = move_delta + right * move_speed;
                        }
                        _ => {}
                    }
                }

                // 更新相机位置
                if move_delta.len() > 0.0 {
                    let from_vec = *look_from; // Point3 derefs to Vec3
                    let new_pos = Point3::new(
                        from_vec.0 + move_delta.0,
                        from_vec.1 + move_delta.1,
                        from_vec.2 + move_delta.2,
                    );
                    camera_pos_clone.set(new_pos);

                    // 如果已经渲染过一次，自动触发重新渲染
                    if *has_rendered_once_clone {
                        // 使用 setTimeout 延迟一点，避免过于频繁的渲染
                        let window = web_sys::window().unwrap();
                        let render_scene_timeout = render_scene_clone.clone();
                        let rendering_timeout = rendering_clone3.clone();

                        let timeout_closure = Closure::wrap(Box::new(move || {
                            if !*rendering_timeout {
                                render_scene_timeout.emit(());
                            }
                        })
                            as Box<dyn FnMut()>);

                        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                            timeout_closure.as_ref().unchecked_ref(),
                            100, // 延迟100ms，避免过于频繁的渲染
                        );

                        timeout_closure.forget();
                    }
                }
            }) as Box<dyn FnMut()>);

            let interval_id = window
                .set_interval_with_callback_and_timeout_and_arguments_0(
                    closure.as_ref().unchecked_ref(),
                    16, // 约60fps
                )
                .unwrap();

            // 保存closure以避免被drop
            closure.forget();

            // 清理函数
            move || {
                window
                    .remove_event_listener_with_callback(
                        "keydown",
                        keydown_handler.as_ref().unchecked_ref(),
                    )
                    .unwrap();
                window
                    .remove_event_listener_with_callback(
                        "keyup",
                        keyup_handler.as_ref().unchecked_ref(),
                    )
                    .unwrap();
                window.clear_interval_with_handle(interval_id);
                keydown_handler.forget();
                keyup_handler.forget();
            }
        });
    }

    html! {
        <div class="app">
            <h1>{ "Ray Tracing in Rust" }</h1>
            <button onclick={Callback::from(move |_| render_scene_for_button.emit(()))} disabled={*rendering}>
                { if *rendering { "Rendering..." } else { "Start Render" } }
            </button>
            <div>
                <canvas ref={canvas_ref} style="border: 1px solid #ccc; margin-top: 20px;" />
            </div>
        </div>
    }
}
