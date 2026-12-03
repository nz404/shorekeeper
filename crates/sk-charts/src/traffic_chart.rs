use plotters::prelude::*;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ChartError {
    #[error("Gagal menggambar grafik: {0}")]
    Draw(String),
}

pub struct TrafficDataPoint {
    pub time_label: String,
    pub rx_mbps: f32,
    pub tx_mbps: f32,
}

/// Tanpa fitur font (ttf/ab_glyph) plotters tidak menggambar teks sama sekali, dan memakai font
/// sistem membuat hasil bergantung pada server. Font dibundel dan didaftarkan sekali sebagai
/// "sans-serif" (Liberation Sans, SIL OFL; lihat assets/FONT-LICENSE.txt).
fn ensure_font() {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| {
        if plotters::style::register_font(
            "sans-serif",
            plotters::style::FontStyle::Normal,
            include_bytes!("../assets/LiberationSans-Regular.ttf"),
        )
        .is_err()
        {
            tracing::warn!("Gagal mendaftarkan font grafik; teks grafik mungkin tidak tampil.");
        }
    });
}

pub fn generate_traffic_chart(
    alias: &str,
    points: &[TrafficDataPoint],
) -> Result<Vec<u8>, ChartError> {
    ensure_font();
    let width = 800;
    let height = 400;
    let mut buffer = vec![0u8; width * height * 3];

    {
        let root = BitMapBackend::with_buffer(&mut buffer, (width as u32, height as u32))
            .into_drawing_area();
        root.fill(&RGBColor(30, 30, 30))
            .map_err(|e| ChartError::Draw(e.to_string()))?;

        let max_val = points
            .iter()
            .map(|p| p.rx_mbps.max(p.tx_mbps))
            .fold(0.0f32, f32::max)
            .max(1.0);

        let n = points.len().max(1);

        let mut chart = ChartBuilder::on(&root)
            .caption(
                format!("Traffic Stats: {alias}"),
                ("sans-serif", 24).into_font().color(&WHITE),
            )
            .margin(10)
            .x_label_area_size(40)
            .y_label_area_size(50)
            .build_cartesian_2d(0..n, 0.0f32..(max_val * 1.15))
            .map_err(|e| ChartError::Draw(e.to_string()))?;

        chart
            .configure_mesh()
            .axis_style(WHITE)
            .bold_line_style(RGBColor(70, 70, 70))
            .light_line_style(RGBColor(40, 40, 40))
            .label_style(("sans-serif", 14).into_font().color(&WHITE))
            .y_desc("Mbps")
            .draw()
            .map_err(|e| ChartError::Draw(e.to_string()))?;

        // Download (RX) Series - Blue
        chart
            .draw_series(LineSeries::new(
                points.iter().enumerate().map(|(i, p)| (i, p.rx_mbps)),
                &RGBColor(54, 162, 235),
            ))
            .map_err(|e| ChartError::Draw(e.to_string()))?
            .label("Download (Mbps)")
            .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], RGBColor(54, 162, 235)));

        // Upload (TX) Series - Red
        chart
            .draw_series(LineSeries::new(
                points.iter().enumerate().map(|(i, p)| (i, p.tx_mbps)),
                &RGBColor(255, 99, 132),
            ))
            .map_err(|e| ChartError::Draw(e.to_string()))?
            .label("Upload (Mbps)")
            .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], RGBColor(255, 99, 132)));

        chart
            .configure_series_labels()
            .background_style(RGBColor(40, 40, 40))
            .border_style(WHITE)
            .label_font(("sans-serif", 14).into_font().color(&WHITE))
            .draw()
            .map_err(|e| ChartError::Draw(e.to_string()))?;

        root.present()
            .map_err(|e| ChartError::Draw(e.to_string()))?;
    }

    // Convert raw RGB to PNG format
    let mut png_buffer = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new(&mut png_buffer);
    image::ImageEncoder::write_image(
        encoder,
        &buffer,
        width as u32,
        height as u32,
        image::ExtendedColorType::Rgb8,
    )
    .map_err(|e| ChartError::Draw(e.to_string()))?;

    Ok(png_buffer)
}
