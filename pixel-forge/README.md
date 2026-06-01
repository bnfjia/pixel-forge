# PixelForge

像素动图横幅生成器 — 为 noosdaily 品牌生成 335×100 像素画风格动图横幅。

## 技术栈

| 层 | 技术 |
|---|---|
| 前端 | SvelteKit 5 (runes) + Svelte 5 |
| 后端 | Tauri 2 (Rust) |
| 图像处理 | image crate (Rust) |
| AI 生成 | opencode CLI (DeepSeek / GPT / Claude) |
| 导出格式 | GIF / APNG |

## 功能

- **提示词生成**：两步 AI 生成或模板快速生成，输出背景/noosdaily文字/元素/特效 4 层提示词
- **素材管理**：3 个模块 Tab（背景 / noosdaily / 元素特效），独立管理素材与图层
- **图层合成**：拖拽定位、缩放预览、帧率调速、GIF/APNG 导出
- **事件数据库**：24 节气 + 公历节日 + 传统节日 + 纪念日，自动匹配当日主题
- **项目持久化**：保存/加载项目配置

## 项目结构

```
pixel-forge/
├── src/                          # SvelteKit 前端
│   ├── lib/
│   │   ├── components/
│   │   │   ├── PromptPanel.svelte    # 提示词面板
│   │   │   ├── AssetPanel.svelte     # 素材面板（3模块Tab）
│   │   │   └── ComposePanel.svelte   # 合成面板（预览+导出）
│   │   ├── stores/
│   │   │   ├── project.svelte.js     # 项目状态
│   │   │   ├── assets.svelte.js      # 素材状态
│   │   │   └── dailyEvents.js        # 事件数据加载
│   │   ├── data/
│   │   │   ├── events.json           # 节气/节日/纪念日数据
│   │   │   └── milestones.json       # 里程碑事件数据
│   │   └── utils/
│   │       └── invoke.js             # 安全 invoke 封装
│   └── routes/
│       └── +page.svelte              # 主页面
├── src-tauri/                    # Rust 后端
│   └── src/
│       ├── lib.rs                     # Tauri 命令入口
│       ├── core/
│       │   ├── compositor.rs          # 图层合成（rayon 并行）
│       │   ├── exporter.rs            # GIF/APNG 导出
│       │   ├── image_processor.rs     # 图像处理（缩放/裁剪/去背景）
│       │   └── prompt_generator.rs    # AI 提示词生成
│       ├── models/
│       │   ├── asset.rs               # 素材模型
│       │   ├── export.rs              # 导出请求模型
│       │   ├── project.rs             # 项目配置模型
│       │   └── timeline.rs            # 时间线/图层模型
│       └── utils/
│           └── config.rs              # 配置管理
├── package.json
├── vite.config.js
└── svelte.config.js
```

## 开发

```bash
# 安装前端依赖
npm install

# 开发模式
npm run tauri dev

# 构建
npm run tauri build
```

## 配置

首次启动自动生成 `~/.config/pixel-animation-generator/config.json`：

```json
{
  "output": {
    "default_width": 335,
    "default_height": 100,
    "default_frames": 12,
    "default_frame_duration_ms": 100
  },
  "opencode": {
    "model": "opencode/deepseek-v4-flash-free"
  }
}
```

## 安全

- 输入/输出路径校验，阻止路径遍历和系统目录写入
- AI 模型白名单，防止命令注入
- opencode 调用通过临时文件 + stdin 传递 prompt，避免 shell 注入
- 配置保存前校验模型和参数范围

## License

Private — noosdaily
