# Making the 25-second walkthrough

The offline UI suite produces the three source screenshots under `target`. The library and badge changes use synthetic data. No live Steam window or account is recorded.

Run the verified desktop build with UI tests first. Use Node 22, the desktop dependencies, Edge or Chrome, GSAP 3.14.2 and FFmpeg on PATH. From the repository root, run `node docs/media/render.mjs /path/to/gsap/dist/gsap.min.js`. The script writes the preview and a silent 1280 × 720 H.264 video at 20 fps. Set `IDLE_MASTER_LOW_IMPACT=1` for software rendering. Review the crops if the UI layout changes.
