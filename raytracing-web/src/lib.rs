use raytracing_core::*;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};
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

    let start_render = {
        let rendering = rendering.clone();
        let canvas_ref = canvas_ref.clone();

        Callback::from(move |_| {
            rendering.set(true);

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

            // 创建相机
            let camera = Camera::new()
                .with_aspect_ratio(16.0 / 9.0)
                .with_image_width(400)
                .with_samples_per_pixel(10)
                .with_max_depth(10)
                .with_vfov(20.0)
                .with_look_from(Point3::new(13., 2., 3.))
                .with_look_at(Point3::new(0., 0., 0.))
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

    html! {
        <div class="app">
            <h1>{ "Ray Tracing in Rust" }</h1>
            <button onclick={start_render} disabled={*rendering}>
                { if *rendering { "Rendering..." } else { "Start Render" } }
            </button>
            <div>
                <canvas ref={canvas_ref} style="border: 1px solid #ccc; margin-top: 20px;" />
            </div>
        </div>
    }
}
