use gpui::{AnyElement, IntoElement as _, PathBuilder, Styled as _, canvas, point, px, rgb};

use crate::theme;

/// 绘制鼠标轮廓。角度示意与自定义页面共用同一组矢量路径。
pub fn render(angle: f32, detailed: bool) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let center = bounds.center();
            let scale = if detailed { 1.0 } else { 0.58 };
            let radians = angle.to_radians();
            let (sin, cos) = radians.sin_cos();
            let point_at = |x: f32, y: f32| {
                let x = x * scale;
                let y = y * scale;
                point(
                    center.x + px(x * cos - y * sin),
                    center.y + px(x * sin + y * cos),
                )
            };

            if !detailed {
                let mut axes = PathBuilder::stroke(px(1.));
                axes = axes.dash_array(&[px(2.), px(3.)]);
                axes.move_to(point(center.x - px(100.), center.y));
                axes.line_to(point(center.x + px(100.), center.y));
                axes.move_to(point(center.x, center.y - px(88.)));
                axes.line_to(point(center.x, center.y + px(88.)));
                if let Ok(path) = axes.build() {
                    window.paint_path(path, rgb(theme::TEXT_MUTED));
                }
            }

            let mut outline = PathBuilder::stroke(px(if detailed { 2. } else { 3. }));
            // 正视图的主键前缘向两侧倾斜，中间留出滚轮桥接区。
            outline.move_to(point_at(-10., -126.));
            outline.line_to(point_at(-54., -110.));
            outline.cubic_bezier_to(
                point_at(-62., -100.),
                point_at(-60., -109.),
                point_at(-62., -106.),
            );
            outline.cubic_bezier_to(
                point_at(-60., 0.),
                point_at(-63., -75.),
                point_at(-61., -30.),
            );
            outline.cubic_bezier_to(
                point_at(-64., 61.),
                point_at(-60., 25.),
                point_at(-64., 43.),
            );
            outline.cubic_bezier_to(
                point_at(0., 126.),
                point_at(-65., 101.),
                point_at(-35., 126.),
            );
            outline.cubic_bezier_to(point_at(64., 61.), point_at(35., 126.), point_at(65., 101.));
            outline.cubic_bezier_to(point_at(60., 0.), point_at(64., 43.), point_at(60., 25.));
            outline.cubic_bezier_to(
                point_at(62., -100.),
                point_at(61., -30.),
                point_at(63., -75.),
            );
            outline.cubic_bezier_to(
                point_at(54., -110.),
                point_at(62., -106.),
                point_at(60., -109.),
            );
            outline.line_to(point_at(10., -126.));
            outline.line_to(point_at(10., -118.));
            outline.line_to(point_at(-10., -118.));
            outline.close();
            if let Ok(path) = outline.build() {
                window.paint_path(path, rgb(theme::TEXT_PRIMARY));
            }

            let mut details = PathBuilder::stroke(px(if detailed { 1.5 } else { 2. }));
            // 左右主键的内边缘、后缘和中央桥接结构。
            details.move_to(point_at(-54., -110.));
            details.cubic_bezier_to(
                point_at(-54., -15.),
                point_at(-55., -80.),
                point_at(-55., -40.),
            );
            details.cubic_bezier_to(
                point_at(-44., -6.),
                point_at(-54., -9.),
                point_at(-51., -6.),
            );
            details.line_to(point_at(44., -6.));
            details.cubic_bezier_to(point_at(54., -15.), point_at(51., -6.), point_at(54., -9.));
            details.cubic_bezier_to(
                point_at(54., -110.),
                point_at(55., -40.),
                point_at(55., -80.),
            );
            details.move_to(point_at(-10., -126.));
            details.line_to(point_at(-10., -59.));
            details.cubic_bezier_to(
                point_at(-7., -54.),
                point_at(-10., -56.),
                point_at(-9., -54.),
            );
            details.line_to(point_at(7., -54.));
            details.cubic_bezier_to(point_at(10., -59.), point_at(9., -54.), point_at(10., -56.));
            details.line_to(point_at(10., -126.));
            details.move_to(point_at(-7., -118.));
            details.line_to(point_at(-7., -95.));
            details.line_to(point_at(7., -95.));
            details.line_to(point_at(7., -118.));
            details.move_to(point_at(-3., -108.));
            details.line_to(point_at(3., -108.));
            details.move_to(point_at(0., -54.));
            details.line_to(point_at(0., -6.));

            // 滚轮槽及内部纹理。
            details.move_to(point_at(-6., -92.));
            details.cubic_bezier_to(
                point_at(-8., -88.),
                point_at(-8., -92.),
                point_at(-8., -90.),
            );
            details.line_to(point_at(-8., -60.));
            details.cubic_bezier_to(
                point_at(-5., -56.),
                point_at(-8., -57.),
                point_at(-7., -56.),
            );
            details.line_to(point_at(5., -56.));
            details.cubic_bezier_to(point_at(8., -60.), point_at(7., -56.), point_at(8., -57.));
            details.line_to(point_at(8., -88.));
            details.cubic_bezier_to(point_at(6., -92.), point_at(8., -90.), point_at(8., -92.));
            details.close();
            for y in [-88., -85., -82., -79., -76., -73., -70., -67., -64., -61.] {
                details.move_to(point_at(-6., y));
                details.line_to(point_at(6., y));
            }

            if detailed {
                // 左侧按键与外壳之间保留可见轮廓。
                for (top, bottom) in [(-43., -8.), (-4., 32.)] {
                    details.move_to(point_at(-60., top));
                    details.cubic_bezier_to(
                        point_at(-64., top + 4.),
                        point_at(-63., top),
                        point_at(-64., top + 2.),
                    );
                    details.line_to(point_at(-64., bottom - 4.));
                    details.line_to(point_at(-59., bottom));
                    details.line_to(point_at(-60., top));
                }
            }
            if let Ok(path) = details.build() {
                window.paint_path(path, rgb(theme::TEXT_PRIMARY));
            }

            if detailed {
                let mut leaders = PathBuilder::stroke(px(1.));
                for (y, end_x, end_y) in [
                    (35., 43., 60.),
                    (105., 78., 66.),
                    (175., 16., 112.),
                    (245., 16., 151.),
                ] {
                    leaders.move_to(point(bounds.left(), bounds.top() + px(y)));
                    leaders.line_to(point(bounds.left() + px(10.), bounds.top() + px(y)));
                    leaders.line_to(point(bounds.left() + px(end_x), bounds.top() + px(end_y)));
                }
                for (y, end_x, end_y) in [
                    (35., 117., 60.),
                    (105., 83., 64.),
                    (175., 83., 78.),
                    (245., 140., 138.),
                ] {
                    leaders.move_to(point(bounds.right(), bounds.top() + px(y)));
                    leaders.line_to(point(bounds.right() - px(10.), bounds.top() + px(y)));
                    leaders.line_to(point(bounds.left() + px(end_x), bounds.top() + px(end_y)));
                }
                if let Ok(path) = leaders.build() {
                    window.paint_path(path, rgb(theme::BORDER_STRONG));
                }
            }
        },
    )
    .size_full()
    .into_any_element()
}
