//! Extract viewBox / width / height from raw SVG text without an XML parser.

#[derive(Debug)]
pub struct SvgMeta {
    pub view_box: Option<String>,
    pub width:    Option<String>,
    pub height:   Option<String>,
}

pub fn extract(svg_text: &str) -> SvgMeta {
    let head = &svg_text[..svg_text.len().min(8192)];

    let view_box = attr(head, "viewBox").or_else(|| attr(head, "viewbox"));
    let width    = attr(head, "width");
    let height   = attr(head, "height");

    let (w_final, h_final) = match (&width, &height, &view_box) {
        (Some(w), Some(h), _) => (Some(w.clone()), Some(h.clone())),
        _ => {
            if let Some(vb) = &view_box {
                let parts: Vec<&str> = vb.split_whitespace().collect();
                if parts.len() == 4 {
                    let w = width.clone().unwrap_or_else(|| parts[2].to_owned());
                    let h = height.clone().unwrap_or_else(|| parts[3].to_owned());
                    (Some(w), Some(h))
                } else {
                    (width, height)
                }
            } else {
                (width, height)
            }
        }
    };

    SvgMeta { view_box, width: w_final, height: h_final }
}

fn attr(head: &str, attr_name: &str) -> Option<String> {
    let needle = attr_name.to_lowercase();
    let lower  = head.to_lowercase();
    let bytes  = head.as_bytes();

    let mut from = 0usize;
    loop {
        let rel = lower[from..].find(&needle)?;
        let pos = from + rel;

        let before     = pos.checked_sub(1).map(|i| bytes[i]);
        let after_name = pos + needle.len();
        let next       = bytes.get(after_name).copied();

        if before.map_or(true, |b| b.is_ascii_whitespace()) && next == Some(b'=') {
            let after_eq = after_name + 1;
            if after_eq >= bytes.len() { return None; }
            let quote = bytes[after_eq];
            if quote == b'"' || quote == b'\'' {
                let start = after_eq + 1;
                let end   = bytes[start..].iter().position(|&b| b == quote)?;
                return Some(head[start..start + end].to_owned());
            }
        }

        from = pos + 1;
        if from >= lower.len() { break; }
    }
    None
}
