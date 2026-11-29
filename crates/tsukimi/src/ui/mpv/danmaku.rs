use dandanapi_client::CommentData;
use gettextrs::gettext;
use mutsumi::*;

pub(super) fn parse_local_danmaku(bytes: &[u8]) -> anyhow::Result<Vec<Danmaku>> {
    let mut comments = parse_bilibili_xml(std::str::from_utf8(bytes)?)?;
    comments.retain(|comment| {
        comment.start.is_finite() && comment.start >= 0.0 && !comment.content.trim().is_empty()
    });
    anyhow::ensure!(
        !comments.is_empty(),
        "{}",
        gettext("No playable danmaku found in the file")
    );
    Ok(comments)
}

pub trait DanmakuExt {
    fn into_danmaku(self) -> Danmaku;
}

impl DanmakuExt for CommentData {
    fn into_danmaku(self) -> Danmaku {
        let Some(m) = self.m else {
            return Danmaku {
                content: String::new(),
                start: 0.0,
                color: Color {
                    r: 0,
                    g: 0,
                    b: 0,
                    a: 0,
                },
                mode: DanmakuMode::Scroll,
            };
        };

        let Some(p) = self.p else {
            return Danmaku {
                content: m,
                start: 0.0,
                color: Color {
                    r: 255,
                    g: 255,
                    b: 255,
                    a: 255,
                },
                mode: DanmakuMode::Scroll,
            };
        };

        let parts: Vec<&str> = p.split(',').collect();
        let start = parts
            .first()
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or_default();
        let mode = parts
            .get(1)
            .and_then(|s| s.parse::<u8>().ok())
            .unwrap_or_default();
        let color = parts
            .get(2)
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or_default();

        Danmaku {
            content: m,
            start: start * 1000.0,
            color: Color {
                r: ((color >> 16) & 0xFF) as u8,
                g: ((color >> 8) & 0xFF) as u8,
                b: (color & 0xFF) as u8,
                a: 255,
            },
            mode: match mode {
                4 => DanmakuMode::BottomCenter,
                5 => DanmakuMode::TopCenter,
                _ => DanmakuMode::Scroll,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_dandanplay_comment_parameters() {
        let top = CommentData {
            cid: None,
            p: Some("12.5,5,16711680,0".to_owned()),
            m: Some("top".to_owned()),
        }
        .into_danmaku();
        assert_eq!(top.content, "top");
        assert_eq!(top.start, 12_500.0);
        assert_eq!(
            (top.color.r, top.color.g, top.color.b, top.color.a),
            (255, 0, 0, 255)
        );
        assert_eq!(top.mode, DanmakuMode::TopCenter);

        let bottom = CommentData {
            cid: None,
            p: Some("1,4,255,0".to_owned()),
            m: Some("bottom".to_owned()),
        }
        .into_danmaku();
        assert_eq!(bottom.mode, DanmakuMode::BottomCenter);
    }

    #[test]
    fn imports_local_bilibili_timestamps_colors_and_display_modes() {
        let xml = r#"<i>
            <d p="10,1,25,16777215,0,0,0,4"/>
            <d p="12.5,1,25,16777215,0,0,0,1">A &amp; B</d>
            <d p="20.25,5,25,16711680,0,0,0,2">自定义弹幕</d>
            <d p="32,4,25,255,0,0,0,3">Bottom</d>
        </i>"#;
        let comments = parse_local_danmaku(xml.as_bytes()).unwrap();
        assert_eq!(comments.len(), 3);
        assert_eq!(comments[0].start, 12_500.0);
        assert_eq!(comments[0].content, "A & B");
        assert_eq!(comments[0].mode, DanmakuMode::Scroll);
        assert_eq!(comments[1].start, 20_250.0);
        assert_eq!(comments[1].content, "自定义弹幕");
        assert_eq!(comments[1].color.r, 255);
        assert_eq!(comments[1].mode, DanmakuMode::TopCenter);
        assert_eq!(comments[2].mode, DanmakuMode::BottomCenter);
    }

    #[test]
    fn rejects_files_with_no_playable_comments() {
        for xml in [
            "",
            "<i/>",
            r#"<i><d p="1,1,25,16777215,0,0,0,1">unfinished"#,
            r#"<i><d p="NaN,1,25,16777215,0,0,0,1">discard</d></i>"#,
        ] {
            assert!(parse_local_danmaku(xml.as_bytes()).is_err(), "{xml}");
        }
        assert!(parse_local_danmaku(&[0xff]).is_err());
    }
}
