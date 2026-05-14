import init, { Blueprint } from "./pkg/bpwriter.js";

await init();

const els = {
  upload: document.getElementById("image-upload"),
  exportName: document.getElementById("export-name"),
  gridWidth: document.getElementById("grid-width"),
  gridHeight: document.getElementById("grid-height"),
  brightness: document.getElementById("brightness"),
  brightnessValue: document.getElementById("brightness-value"),
  spacing: document.getElementById("spacing"),
  generate: document.getElementById("generate"),
  build: document.getElementById("build"),
  imageContainer: document.getElementById("image-container"),
  status: document.getElementById("status"),
};

let uploadedImageUrl = null;

els.brightness.addEventListener("input", () => {
  els.brightnessValue.textContent = Number(els.brightness.value).toFixed(2);
});

els.upload.addEventListener("change", () => {
  const file = els.upload.files?.[0];
  if (!file) return;

  if (uploadedImageUrl) {
    URL.revokeObjectURL(uploadedImageUrl);
  }

  uploadedImageUrl = URL.createObjectURL(file);
  els.exportName.value = file.name.replace(/\.[^/.]+$/, "") || "pixels";
  generatePixelGrid();
});

els.generate.addEventListener("click", generatePixelGrid);
els.build.addEventListener("click", writeBlueprint);

function getSettings() {
  return {
    width: Number(els.gridWidth.value),
    height: Number(els.gridHeight.value),
    brightness: Number(els.brightness.value),
    spacing: Number(els.spacing.value),
    exportName: sanitizeName(els.exportName.value || "pixels"),
  };
}

function generatePixelGrid() {
  if (!uploadedImageUrl) {
    els.status.textContent = "Upload an image first";
    return;
  }

  const { width, height } = getSettings();

  els.imageContainer.innerHTML = "";

  const canvas = document.createElement("canvas");
  canvas.id = "pixels";
  canvas.className = "pixel-canvas";
  canvas.width = width;
  canvas.height = height;
  canvas.style.width = `${width * 12}px`;
  canvas.style.height = `${height * 12}px`;
  canvas.style.imageRendering = "pixelated";

  const ctx = canvas.getContext("2d");
  ctx.imageSmoothingEnabled = false;
  ctx.webkitImageSmoothingEnabled = false;
  ctx.mozImageSmoothingEnabled = false;

  const img = new Image();

  img.onload = () => {
    ctx.clearRect(0, 0, width, height);
    ctx.drawImage(img, 0, 0, width, height);
    els.status.textContent = `${width} × ${height} signs`;
  };

  img.src = uploadedImageUrl;

  els.imageContainer.appendChild(canvas);
}

function writeBlueprint() {
  const canvas = document.getElementById("pixels");

  if (!canvas) {
    els.status.textContent = "Generate a preview first";
    return;
  }

  const { width, height, brightness, spacing, exportName } = getSettings();

  const bp = new Blueprint(width, height);
  bp.set_spacing_cm(spacing);

  const ctx = canvas.getContext("2d");
  const colours = ctx.getImageData(0, 0, width, height).data;

  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const i = (y * width + x) * 4;

      bp.set_color(
        x,
        y,
        srgbToLinear(colours[i]) * brightness,
        srgbToLinear(colours[i + 1]) * brightness,
        srgbToLinear(colours[i + 2]) * brightness,
        colours[i + 3] / 255
      );
    }
  }

  const sbp = bp.export_sbp();
  const cfg = bp.export_sbpcfg(exportName);

  download(`${exportName}.sbp`, sbp);
  download(`${exportName}.sbpcfg`, cfg);

  els.status.textContent = `Exported ${exportName}.sbp and .sbpcfg`;
}

function download(name, bytes) {
  const blob = new Blob([bytes], { type: "application/octet-stream" });
  const url = URL.createObjectURL(blob);

  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  a.click();

  URL.revokeObjectURL(url);
}

function srgbToLinear(v) {
  v /= 255;

  if (v <= 0.04045) {
    return v / 12.92;
  }

  return Math.pow((v + 0.055) / 1.055, 2.4);
}

function sanitizeName(name) {
  return name
    .trim()
    .replace(/[<>:"/\\|?*\x00-\x1F]/g, "_")
    .replace(/\s+/g, "_")
    .slice(0, 80) || "pixels";
}
