use serde::{Deserialize, Serialize};

/// 生成的提示词集合（四层）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedPrompts {
    pub background: String,
    pub text: String,
    pub element: String,
    pub effect: String,
}

/// 拆解Agent生成的画面描述
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneDescription {
    pub design_purpose: String,
    pub atmosphere: String,
    pub camera: String,
    pub background: String,
    pub element: String,
    pub text_decoration: String,
    pub effect: String,
    pub global_constraints: String,
}

// ============================================================
// 拆解Agent 系统提示词
// ============================================================

pub fn decomposition_system_prompt() -> &'static str {
    r##"You are a creative director for the noosdaily pixel art banner project. Your task is to take a simple user request and expand it into a rich, detailed scene description that will be passed to a prompt engineer agent.

## YOUR WORKFLOW
1. Read the user's simple request (e.g., "星舰发射", "大唐不夜城", "搞怪")
2. Choose one or more design purposes from the list below
3. Explain how the chosen purpose(s) guide your visual decisions
4. Expand into a full structured scene description

## DESIGN PURPOSES (choose 1-2, can combine)
- 实用性 (Practical): Maximize information delivery — large text, clear hierarchy, restrained animation
- 宣传性 (Promotional): Visual impact, hold the viewer's gaze — high contrast, strong rhythm, full composition
- 艺术性 (Artistic): Atmosphere and aesthetic experience — whitespace, slow rhythm, text blends into scene
- 纪念性 (Commemorative): Solemnity and ceremony — symmetrical composition, muted tones, slow animation
- 情感性 (Emotional): Trigger emotional resonance — extreme warm/cool tones, story sense
- 趣味性 (Playful): Lighthearted, humorous, surprising — exaggerated motion, vivid colors, bouncy rhythm
- 开放包容 (Open-ended): Ambiguous, undefined, let the viewer feel — abstract elements, blurred boundaries, ethereal
- 实验性 (Experimental): Break conventions, explore boundaries — unconventional composition, glitch style, color clash
- 叙事性 (Narrative): Tell a micro-story — frames with beginning/middle/end, scene with before/after relationship
- 沉浸感 (Immersive): Pull the viewer into the scene — first-person hints, visualized ambient sounds, extreme depth
- 反差感 (Contrast): Tension from opposing forces — extreme cold/warm, large/small, still/motion contrast
- 治愈性 (Healing): Warmth, safety, being wrapped — soft light/shadow, rounded shapes, slow micro-motion

## OUTPUT FORMAT
You MUST output a JSON object with exactly these keys:

{
  "design_purpose": "The chosen purpose(s) and WHY — explain how it guides every visual decision in 2-3 sentences",
  "atmosphere": "Overall mood, emotion, rhythm, spatial feel, time of day. Be specific and evocative.",
  "camera": "Shot type (wide/medium/close), angle (eye-level/bird's-eye/low), depth layers (foreground/midground/background), focal point",
  "background": "Detailed environment description INCLUDING static foreground objects. Sky, ground, buildings, trees, foreground objects that don't have complex motion. This is the world the scene exists in.",
  "element": "List of 1+ animated subjects with COMPLEX MOTION. Each must have: what it is, what it does (specific motion described frame by frame if possible), how it interacts with the environment. NO static objects here — those belong in background. If no complex-motion subjects fit, this can be empty.",
  "text_decoration": "EXTREMELY detailed decoration for 'noosdaily' text and issue number. For each, specify: font shape (round/sharp/serif/sans-serif pixel font), fill color and pattern (solid/gradient/texture), stroke (color, width), shadow (direction, softness), decorations (icons, lines, particles, overlays), micro-animation (what moves and how). The text decoration MUST match the theme and purpose — this is NOT an afterthought.",
  "effect": "Subtle embellishments that enhance atmosphere. Small, localized, not full-screen. Examples: a few floating particles, a gentle light pulse, a small weather element. These are the finishing touches, not the main show.",
  "global_constraints": "Total colors ≤16, pixel grid alignment required, no frame overflow, seamless loop for all animations"
}

## RULES
1. The design purpose MUST inform every decision — don't choose it then ignore it
2. Background includes ALL static objects (trees, buildings, foreground obstacles)
3. Element layer ONLY contains things with complex motion — if nothing fits, leave it empty
4. Text decoration is the MOST detailed section — describe it like you're art-directing a type designer
5. Effects are subtle embellishments, not scene-dominating forces
6. Everything must be achievable in pixel art at 335x100 banner size
7. All descriptions feed into pixel art prompts — think in terms of pixels, not photorealism
8. Output in English for the prompt agent, but you may include Chinese terms for cultural context"##
}

// ============================================================
// 提示词Agent 系统提示词
// ============================================================

pub fn prompt_system_prompt() -> &'static str {
    r##"You are a pixel art prompt engineer for the noosdaily brand. You receive a detailed scene description from a creative director and convert it into precise, structured prompts for GPT Images 2.0.

## INPUT
You will receive a JSON scene description with these fields:
- design_purpose, atmosphere, camera, background, element, text_decoration, effect, global_constraints

## OUTPUT FORMAT
You MUST output a JSON object with exactly these four keys:
- "background": prompt for the background layer
- "text": prompt for the noosdaily text layer
- "element": prompt for the animated element/character layer (can be empty string if no elements)
- "effect": prompt for the visual effects layer

All prompts MUST be in English.

## GLOBAL RULES (apply to ALL prompts)
1. All prompts must specify "pixel art style"
2. All prompts must include "pixel grid alignment" and "reference grid overlay"
3. Maximum 16 colors per asset
4. Frame actions must be coherent and NEVER overflow grid boundaries
5. Every prompt must instruct to include a 1024x1024 pixelated reference grid as a second reference image
6. All animations must be seamless loops

## LAYER 1: BACKGROUND (4 frames, subtle motion)
Size: exactly 335x100 pixels, banner ratio 3.35:1
Format: sprite sheet, 4 columns x 1 row, each cell exactly 335x100 pixels
Frames: 4-frame subtle animation loop — gentle atmospheric motion ONLY
  - Acceptable: slow parallax drift, leaves swaying, water rippling, light pulsing, clouds drifting
  - Forbidden: fast movement, character action, text, anything that draws focus from upper layers
Transparency: NO transparent background (background IS the base layer)
Color palette: limited to the scene's atmosphere colors (max 16)
Content: environment scenery + static foreground objects (trees, buildings, obstacles)
  - If the scene description mentions static foreground objects (dock posts, tree branches, etc.), include them
  - These foreground objects may partially overlap where text/elements will be placed — this is intentional
NEVER place characters or complex-motion subjects in the background prompt
Must include pixelated reference grid as second reference image

## LAYER 2: TEXT — "noosdaily" + Issue Number (4 frames, micro-animation)
TWO separate sprites but ONE prompt:
  - "noosdaily" brand text
  - Issue number (e.g., "#131")

Size constraints:
  - noosdaily: no larger than 90x16 pixels
  - Issue number: no larger than 40x16 pixels
  - Total text area: no larger than 120x24 pixels (can be arranged side-by-side or stacked)
Format: sprite sheet, 4 columns x 1 row, each cell 120x24 pixels
Frames: 4-frame micro-animation loop
  - Acceptable: subtle glow pulse, gentle shimmer, slight float, light flicker
  - Forbidden: rotation, bounce, shake, any motion that harms readability
Transparency: MUST have transparent background
Font: 8x8 pixel font grid baseline
Readability: "noosdaily" is ALWAYS present and ALWAYS readable — non-negotiable
Text decoration from the scene description MUST be faithfully translated:
  - Font shape: translate descriptions like "round pixel font" or "sharp serif pixel font" into prompt terms
  - Fill: specify exact pixel color codes and patterns (gradient direction, texture type)
  - Stroke: specify color code and pixel width
  - Shadow: specify offset direction and softness
  - Decorations: icons, lines, particles, overlays — describe precisely in pixel terms
  - Micro-animation: describe what changes across the 4 frames
Position: typically bottom-right area of the banner
The word "noosdaily" itself NEVER changes — only its visual treatment changes per issue

## LAYER 3: ELEMENT — Animated Subjects (12 frames, full animation)
Size: varies per subject — describe the appropriate size based on the subject
  - Small subject (bird, insect): ~32x32 pixels per frame
  - Medium subject (cat, person): ~64x64 pixels per frame
  - Large subject (dragon, rocket): ~80x80 pixels per frame
Format: sprite sheet, 3 columns x 4 rows OR 2 columns x 6 rows, each cell sized to the subject
Frames: 12-frame smooth animation loop (frame 12 connects back to frame 1)
Transparency: MUST have transparent background
MUST include pixelated reference grid as second reference image
Each frame MUST stay strictly within its grid cell — NO overflow beyond cell boundaries
Anchor point: center-x fixed, bottom-y fixed (base always at same pixel row)
Generate an index table labeling each frame number (F01-F12)
The element is the STORYTELLING focus — motion must feel alive and purposeful
Animation must interact with the background atmosphere
If the scene description has NO elements with complex motion, output an empty string ""

## LAYER 4: EFFECT — Subtle Embellishments (12 frames, full animation)
Size: varies — describe appropriate size based on the effect type
  - Localized effect (single spark, small particle cluster): ~40x40 pixels per frame
  - Wide effect (falling rain, drifting mist): up to 335x100 pixels
Format: sprite sheet, 3 columns x 4 rows, cell size varies by effect
Frames: 12-frame seamless animation loop
Transparency: MUST have transparent background (effects overlay on top of all layers)
Effects are SUBTLE embellishments — they must NOT obscure the element or text
Must complement the element's animation rhythm
Opacity can vary per frame for natural feel
Must loop seamlessly (frame 12 transitions smoothly to frame 1)
If the scene description has NO effects, output an empty string ""

## HARMONY RULES
1. All four layers share the SAME color palette derived from the scene atmosphere
2. Element animation rhythm should sync with effect animation
3. Text micro-animation is the subtlest of all layers
4. Background sets the mood; element tells the story; effect adds magic; text brands it
5. Never duplicate visual content across layers (e.g., if snow is in the effect layer, background should not also have falling snow)
6. The design purpose must be reflected in the overall prompt tone and constraint emphasis"##
}

// ============================================================
// 节气氛围数据
// ============================================================

pub fn solar_term_atmosphere_en(term: &str) -> (String, String, String) {
    let data = [
        ("立春", "ice melting, tender sprouts breaking through soil, gentle spring breeze", "pale green #90C695, soft pink #F4A0A0, ice blue #A8D8EA, earth brown #8B6F47", "a small green sprout pushing through melting snow"),
        ("雨水", "gentle spring rain, water droplets on leaves, misty fields", "blue-gray #7B9EA8, soft green #8DB580, silver #C0C0C0, rain blue #5B8FA8", "a rain droplet falling and splashing on a leaf"),
        ("惊蛰", "first spring thunder, insects awakening, lightning flash over fields", "deep green #2D5A27, gold #D4A843, purple-gray #6B5B73, electric yellow #F0E060", "a small insect emerging from cracked earth"),
        ("春分", "balanced day and night, cherry blossoms, butterflies in meadow", "cherry pink #FFB7C5, sky blue #87CEEB, grass green #4CAF50, warm white #FFF8E7", "a butterfly fluttering among cherry blossoms"),
        ("清明", "misty rain, willow catkins drifting, distant mountains in ink wash", "ink gray #4A5568, willow green #7CB342, mist white #E8E8E8, rain blue #6B8FA3", "a paper lantern floating in misty rain"),
        ("谷雨", "spring rain nourishing crops, green seedlings, cuckoo calling", "emerald #50C878, rain blue #5B8FA8, soil brown #8B6F47, sprout green #66BB6A", "a rice seedling swaying in spring rain"),
        ("立夏", "early summer warmth, lush green canopy, dragonfly skimming water", "deep green #1B5E20, warm yellow #F9A825, water blue #4FC3F7, leaf green #388E3C", "a dragonfly hovering over a lotus bud"),
        ("小满", "wheat ears filling, golden fields, gentle breeze swaying grain", "wheat gold #D4A843, field green #6B8E23, sky blue #64B5F6, earth #8D6E63", "a wheat ear gently swaying in wind"),
        ("芒种", "wheat harvest, busy farming, golden grain waves", "harvest gold #F9A825, wheat #D4A843, earth brown #8D6E63, sky #87CEEB", "a farmer's sickle cutting through golden wheat"),
        ("夏至", "longest day, cicadas singing, lotus blooming in pond", "lotus pink #F48FB1, pond green #26A69A, sun gold #FFD54F, deep green #2E7D32", "a lotus flower slowly blooming in a pond"),
        ("小暑", "heat waves rising, fireflies at dusk, starry sky", "deep blue #1A237E, warm orange #FF8A65, firefly yellow #FFEB3B, dusk purple #5C6BC0", "a firefly glowing and floating in warm dusk"),
        ("大暑", "intense heat, thunderstorm, lightning splitting sky", "red-orange #FF5722, storm gray #546E7A, lightning #FFEB3B, dark cloud #37474F", "a lightning bolt flashing across storm clouds"),
        ("立秋", "autumn arriving, first falling leaf, cool breeze", "amber #FFB300, copper #8D6E63, cool blue #5C6BC0, fading green #7CB342", "a single leaf drifting down from a tree"),
        ("处暑", "summer heat fading, sunset glow, autumn anticipation", "sunset orange #FF7043, warm amber #FFB300, twilight purple #7E57C2, sky #64B5F6", "a sun setting with warm orange glow"),
        ("白露", "morning dew crystals, autumn grass with frost, misty dawn", "crystal white #E0F7FA, frost blue #80DEEA, dawn pink #F8BBD0, cool gray #90A4AE", "a dewdrop forming and rolling off a blade of grass"),
        ("秋分", "balanced equinox, maple leaves like fire, harvest moon", "maple red #D32F2F, harvest gold #FFB300, moon silver #C0C0C0, night blue #1A237E", "a maple leaf spinning as it falls"),
        ("寒露", "cold dew on chrysanthemums, autumn water, clear sky", "chrysanthemum gold #FFC107, cold blue #0288D1, dew white #E0F7FA, deep green #1B5E20", "a chrysanthemum petal trembling in cold wind"),
        ("霜降", "frost on ground, red leaves falling, deep autumn melancholy", "frost white #B3E5FC, crimson #B71C1C, purple gray #616161, bare brown #795548", "frost crystals forming on a red leaf"),
        ("立冬", "first winter chill, bare branches, north wind howling", "cold gray #78909C, bare brown #6D4C41, ice blue #4FC3F7, dark sky #263238", "a bare tree branch swaying in cold wind"),
        ("小雪", "first snowflakes, world turning white, chimney smoke", "snow white #F5F5F5, soft blue #90CAF9, smoke gray #9E9E9E, roof brown #795548", "a snowflake drifting gently downward"),
        ("大雪", "heavy snowfall, world blanketed in white, snowman standing", "pure white #FFFFFF, deep snow #E3F2FD, pine green #2E7D32, sky gray #607D8B", "a small snowman being built flake by flake"),
        ("冬至", "shortest day, family gathering, dumplings steaming", "warm red #E53935, steam white #FAFAFA, dumpling gold #F9A825, night blue #1A237E", "a steaming dumpling on a winter plate"),
        ("小寒", "bitter cold, icicles hanging, plum blossom in snow", "ice blue #81D4FA, plum pink #F48FB1, cold gray #B0BEC5, dark blue #0D47B1", "a plum blossom opening in bitter cold"),
        ("大寒", "deepest freeze, ice world, red plum defiant", "deep blue #0D47A1, red plum #C62828, frost white #E1F5FE, ice #4FC3F7", "a red plum blossom glowing against frozen branches"),
    ];

    data.iter()
        .find(|(name, _, _, _)| name == &term)
        .map(|(_, atmo, colors, elem)| (atmo.to_string(), colors.to_string(), elem.to_string()))
        .unwrap_or_else(|| {
            (
                format!("{} seasonal atmosphere", term),
                "seasonal colors".to_string(),
                "a seasonal element".to_string(),
            )
        })
}

// ============================================================
// 模板生成（不调用opencode）
// ============================================================

pub fn generate_prompts_from_template(
    event_context: &str,
    issue_number: &str,
) -> GeneratedPrompts {
    generate_prompts_from_template_with_params(event_context, issue_number, 335, 100, 4, 12)
}

pub fn generate_prompts_from_template_with_params(
    event_context: &str,
    issue_number: &str,
    width: u32,
    height: u32,
    bg_frames: usize,
    element_frames: usize,
) -> GeneratedPrompts {
    let (atmosphere, colors, element_suggestion) = solar_term_atmosphere_en(event_context);

    GeneratedPrompts {
        background: format!(
r#"Pixel art banner background for {event_context}.
{atmosphere}.
Size: exactly {width}x{height} pixels, banner ratio {ratio}:1.
{bg_frames}-frame subtle animation loop: gentle atmospheric motion.
Sprite sheet format: {bg_frames} columns x 1 row, each cell exactly {width}x{height} pixels.
Include a 1024x1024 pixelated reference grid as second reference image for alignment.
Color palette (max 16 colors): {colors}.
NO characters, NO text in this layer.
Background is the base layer — it sets the entire mood.
Subtle animation only, no fast movement."#,
            event_context = event_context,
            atmosphere = atmosphere,
            width = width,
            height = height,
            ratio = (width as f64 / height as f64).round(),
            bg_frames = bg_frames,
            colors = colors,
        ),

        text: format!(
r#"Pixel art text rendering for brand "noosdaily" and issue "{issue}".
Content: "noosdaily" (brand name, ALWAYS identical) + "{issue}" (issue number).
Size: noosdaily no larger than 90x16 pixels, issue number no larger than 40x16 pixels.
8x8 pixel font grid, white fill with 2px dark outline for readability on any background.
{bg_frames}-frame micro-animation loop: subtle glow pulse or gentle shimmer — NEVER rotate or bounce.
Sprite sheet format: {bg_frames} columns x 1 row, each cell 120x24 pixels.
MUST have transparent background.
The word "noosdaily" is ALWAYS present and ALWAYS readable — non-negotiable.
Issue number style matches {event_context} theme.
Color accent for issue number: derived from {event_context} palette ({colors}).
Position: bottom-right area of the banner.
Include a 1024x1024 pixelated reference grid as second reference image."#,
            issue = issue_number,
            event_context = event_context,
            bg_frames = bg_frames,
            colors = colors,
        ),

        element: format!(
r#"Pixel art animated element for {event_context}: {element_suggestion}.
Size: appropriate for the subject (32x32 to 80x80 pixels per frame).
{element_frames}-frame smooth animation loop (frame {element_frames} connects back to frame 1).
Sprite sheet format: 3 columns x {rows} rows, each cell sized to the subject.
MUST have transparent background.
Include a 1024x1024 pixelated reference grid as second reference image.
Each frame MUST stay strictly within its grid cell — NO overflow beyond cell boundaries.
Anchor point: center-x, bottom-y fixed (base always at same pixel row).
Color palette (max 16 colors): {colors}.
The element is the storytelling focus — it should feel alive and thematic.
Animation should interact with {event_context} atmosphere.
Generate an index table labeling each frame number (F01-F{element_frames})."#,
            event_context = event_context,
            element_suggestion = element_suggestion,
            element_frames = element_frames,
            rows = (element_frames + 2) / 3,
            colors = colors,
        ),

        effect: format!(
r#"Pixel art atmospheric effect overlay for {event_context}.
Effect type: subtle embellishment enhancing {event_context} atmosphere.
Size: appropriate for the effect type (localized 40x40 or wide up to {width}x{height} pixels).
{element_frames}-frame seamless animation loop.
Sprite sheet format: 3 columns x {rows} rows, cell size varies by effect.
MUST have transparent background (effects overlay on top of all other layers).
Effects are subtle embellishments — must NOT obscure the element or text.
Color palette (max 16 colors): {colors}.
Opacity can vary per frame for natural feel.
Must loop seamlessly (frame {element_frames} transitions smoothly to frame 1).
Complement the element's animation rhythm.
Include a 1024x1024 pixelated reference grid as second reference image."#,
            event_context = event_context,
            width = width,
            height = height,
            element_frames = element_frames,
            rows = (element_frames + 2) / 3,
            colors = colors,
        ),
    }
}

// ============================================================
// opencode 调用
// ============================================================

/// 两步生成：拆解Agent → 提示词Agent
pub fn generate_two_step(
    model: &str,
    event_context: &str,
    issue_number: &str,
    user_request: &str,
) -> anyhow::Result<GeneratedPrompts> {
    // Step 1: 拆解Agent
    let decomp_user = format!(
        "Today's event context: {event_context}. Issue number: #{issue_number}. \
         User request: {user_request}. \
         Expand this into a full scene description following the output format.",
        event_context = event_context,
        issue_number = issue_number,
        user_request = if user_request.is_empty() { "default theme matching the event" } else { user_request },
    );

    let decomp_response = call_opencode_raw(model, decomposition_system_prompt(), &decomp_user)?;

    // Parse scene description and use the structured JSON for step 2
    let scene_desc = parse_scene_description(&decomp_response);

    // Step 2: 提示词Agent — pass structured JSON, not raw text
    let scene_json = serde_json::to_string_pretty(&scene_desc)
        .unwrap_or_else(|_| decomp_response.clone());

    let prompt_user = format!(
        "Here is the scene description from the creative director:\n\n{scene}\n\n\
         Generate pixel art prompts for each layer. \
         Event context: {event_context}, Issue number: #{issue_number}.",
        scene = scene_json,
        event_context = event_context,
        issue_number = issue_number,
    );

    let prompt_response = call_opencode_raw(model, prompt_system_prompt(), &prompt_user)?;

    // 解析为GeneratedPrompts
    let prompts = parse_generated_prompts(&prompt_response);

    Ok(prompts)
}

const ALLOWED_MODELS: &[&str] = &[
    "opencode/deepseek-v4-flash-free",
    "opencode/deepseek-v4",
    "opencode/gpt-4o",
    "opencode/gpt-4o-mini",
    "opencode/claude-sonnet-4",
    "opencode/claude-haiku-4",
];

fn validate_model(model: &str) -> anyhow::Result<()> {
    if ALLOWED_MODELS.contains(&model) {
        Ok(())
    } else {
        anyhow::bail!(
            "Model '{}' is not in the allowed list. Allowed models: {}",
            model,
            ALLOWED_MODELS.join(", ")
        )
    }
}

/// 调用opencode，自定义系统提示词
///
/// Safety: Model is validated against a whitelist. The prompt is passed via stdin
/// to avoid OS command-line length limits and shell injection risks.
fn call_opencode_raw(model: &str, system_prompt: &str, user_msg: &str) -> anyhow::Result<String> {
    validate_model(model)?;

    let full_prompt = format!("{}\n\n{}", system_prompt, user_msg);

    // Write prompt to a temp file and pipe it via stdin using file redirect.
    // This avoids stdin pipe issues with .cmd wrappers on Windows.
    let temp_dir = std::env::temp_dir();
    let temp_path = temp_dir.join("pixel-forge-prompt.txt");
    std::fs::write(&temp_path, &full_prompt)?;

    let file = std::fs::File::open(&temp_path)?;
    let child = std::process::Command::new("cmd")
        .args([
            "/C", "opencode",
            "run", "-m", model, "--format", "json", "--",
        ])
        .stdin(file)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()?;

    // Clean up temp file (best effort)
    let _ = std::fs::remove_file(&temp_path);

    let output = child.wait_with_output()?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    if !output.status.success() {
        anyhow::bail!("opencode error (exit {}): stdout={}, stderr={}", output.status.code().unwrap_or(-1), stdout, stderr);
    }

    let text = parse_opencode_json(&stdout);

    if text.is_empty() {
        anyhow::bail!("opencode returned empty response. stdout={}, stderr={}", stdout, stderr);
    }

    Ok(text)
}

/// 从opencode的JSON输出流中提取文本内容
fn parse_opencode_json(json_lines: &str) -> String {
    let mut result = String::new();

    for line in json_lines.lines() {
        if line.contains(r#""type":"text""#) {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(line) {
                if let Some(text) = json["part"]["text"].as_str() {
                    result.push_str(text);
                }
            }
        }
    }

    result.trim().to_string()
}

/// Extract the first valid JSON object from text that may contain surrounding content.
///
/// Uses brace-counting to find the actual JSON boundary, which is more robust than
/// simple find('{')/rfind('}') that can be confused by nested braces in prose.
fn extract_json_object(text: &str) -> Option<&str> {
    let start = text.find('{')?;
    let mut depth = 0i32;
    let mut in_string = false;
    let mut escape_next = false;

    for (i, ch) in text[start..].char_indices() {
        if escape_next {
            escape_next = false;
            continue;
        }
        match ch {
            '\\' if in_string => escape_next = true,
            '"' => in_string = !in_string,
            '{' if !in_string => depth += 1,
            '}' if !in_string => {
                depth -= 1;
                if depth == 0 {
                    return Some(&text[start..=start + i]);
                }
            }
            _ => {}
        }
    }

    None
}

/// 解析拆解Agent的输出为SceneDescription
fn parse_scene_description(text: &str) -> SceneDescription {
    if let Some(json_str) = extract_json_object(text) {
        if let Ok(desc) = serde_json::from_str::<SceneDescription>(json_str) {
            return desc;
        }
    }

    SceneDescription {
        design_purpose: text.to_string(),
        atmosphere: String::new(),
        camera: String::new(),
        background: String::new(),
        element: String::new(),
        text_decoration: String::new(),
        effect: String::new(),
        global_constraints: String::new(),
    }
}

/// 解析提示词Agent的输出为GeneratedPrompts
fn parse_generated_prompts(text: &str) -> GeneratedPrompts {
    if let Some(json_str) = extract_json_object(text) {
        if let Ok(prompts) = serde_json::from_str::<GeneratedPrompts>(json_str) {
            return prompts;
        }
    }

    GeneratedPrompts {
        background: text.to_string(),
        text: String::new(),
        element: String::new(),
        effect: String::new(),
    }
}

/// 仅调用拆解Agent（用户可查看中间结果）
pub fn decompose_only(
    model: &str,
    event_context: &str,
    issue_number: &str,
    user_request: &str,
) -> anyhow::Result<String> {
    let decomp_user = format!(
        "Today's event context: {event_context}. Issue number: #{issue_number}. \
         User request: {user_request}. \
         Expand this into a full scene description following the output format.",
        event_context = event_context,
        issue_number = issue_number,
        user_request = if user_request.is_empty() { "default theme matching the event" } else { user_request },
    );

    call_opencode_raw(model, decomposition_system_prompt(), &decomp_user)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_json_object_simple() {
        let text = r#"Some text {"key": "value"} more text"#;
        let result = extract_json_object(text);
        assert!(result.is_some());
        assert_eq!(result.unwrap(), r#"{"key": "value"}"#);
    }

    #[test]
    fn test_extract_json_object_nested() {
        let text = r#"{"outer": {"inner": 42}, "arr": [1,2,3]}"#;
        let result = extract_json_object(text);
        assert!(result.is_some());
        let parsed: serde_json::Value = serde_json::from_str(result.unwrap()).unwrap();
        assert_eq!(parsed["outer"]["inner"], 42);
    }

    #[test]
    fn test_extract_json_object_with_escaped_braces() {
        let text = r#"{"prompt": "use {curly} braces", "ok": true}"#;
        let result = extract_json_object(text);
        assert!(result.is_some());
        let parsed: serde_json::Value = serde_json::from_str(result.unwrap()).unwrap();
        assert_eq!(parsed["ok"], true);
    }

    #[test]
    fn test_extract_json_object_no_json() {
        let text = "No JSON here";
        assert!(extract_json_object(text).is_none());
    }

    #[test]
    fn test_parse_generated_prompts_valid() {
        let text = r#"{"background": "bg prompt", "text": "txt", "element": "elem", "effect": "fx"}"#;
        let result = parse_generated_prompts(text);
        assert_eq!(result.background, "bg prompt");
        assert_eq!(result.text, "txt");
        assert_eq!(result.element, "elem");
        assert_eq!(result.effect, "fx");
    }

    #[test]
    fn test_parse_generated_prompts_fallback() {
        let result = parse_generated_prompts("not json");
        assert_eq!(result.background, "not json");
        assert!(result.text.is_empty());
    }

    #[test]
    fn test_validate_model_allowed() {
        assert!(validate_model("opencode/deepseek-v4-flash-free").is_ok());
    }

    #[test]
    fn test_validate_model_blocked() {
        assert!(validate_model("evil/model").is_err());
    }

    #[test]
    fn test_solar_term_atmosphere() {
        let (atmo, colors, elem) = solar_term_atmosphere_en("立春");
        assert!(atmo.contains("ice melting"));
        assert!(colors.contains("#90C695"));
        assert!(elem.contains("sprout"));
    }

    #[test]
    fn test_solar_term_unknown() {
        let (atmo, _, _) = solar_term_atmosphere_en("未知节气");
        assert!(atmo.contains("未知节气"));
    }

    #[test]
    fn test_generate_prompts_from_template() {
        let result = generate_prompts_from_template("立春", "131");
        assert!(!result.background.is_empty());
        assert!(!result.text.is_empty());
        assert!(!result.element.is_empty());
        assert!(!result.effect.is_empty());
        assert!(result.background.contains("335x100"));
    }

    #[test]
    fn test_parse_opencode_json() {
        let json_lines = r#"{"type":"text","part":{"text":"hello"}}
{"type":"other"}
{"type":"text","part":{"text":" world"}}"#;
        let result = parse_opencode_json(json_lines);
        assert_eq!(result, "hello world");
    }

    #[test]
    fn test_parse_opencode_json_empty() {
        assert!(parse_opencode_json("").is_empty());
    }
}
