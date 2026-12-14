// C ABI for the pinned Sharp/libvips buffer transforms. Build-time generation
// retains the upstream worker bodies, including JPEG shrink-on-load and ICC.
#include <algorithm>
#include <cstring>
#include <mutex>
#include <stdexcept>
#include <string>
#include "./pipeline.cc"
#include "./metadata.cc"

#ifdef _WIN32
#define RASTER_EXPORT extern "C" __declspec(dllexport)
#else
#define RASTER_EXPORT extern "C" __attribute__((visibility("default")))
#endif

struct RasterResult {
  char *error, *format, *depth, *space;
  void *data;
  size_t length;
  int width, height, orientation, pages, retained, alpha;
};

struct Metadata : MetadataBaton {
  ~Metadata() {
    g_free(exif); g_free(icc); g_free(iptc); g_free(xmp);
    g_free(tifftagPhotoshop); g_free(gainMap);
  }
};

struct Pipeline : PipelineBaton {
  Pipeline() {
    bufferOut = nullptr;
    leftOffsetPre = widthPre = heightPre = leftOffsetPost = widthPost = heightPost = -1;
    width = height = -1;
    tileCentre = rotateBefore = orientBefore = false;
    fastShrinkOnLoad = true;
    precision = VIPS_PRECISION_INTEGER;
    minAmpl = 0.2;
    gammaOut = 0.0;
    affineMatrix.clear();
    colourspace = VIPS_INTERPRETATION_sRGB;
  }
  ~Pipeline() { g_free(bufferOut); }
};

RASTER_EXPORT void atlas_raster_release(RasterResult *out) noexcept {
  g_free(out->error); g_free(out->format); g_free(out->depth); g_free(out->space); g_free(out->data);
  *out = {};
}

// 0 probes, 1 decodes, 2/3 normalize to JPEG/WebP, 4/5 resize a request by one axis.
RASTER_EXPORT void atlas_raster_run(int op, const unsigned char *data, size_t length,
    int width, int height, int quality, int effort, RasterResult *out) noexcept {
  *out = {};
  try {
    static std::once_flag init;
    std::call_once(init, []() {
      if (vips_init("sharp")) throw std::runtime_error(vips_error_buffer());
      g_log_set_handler("VIPS", G_LOG_LEVEL_WARNING, sharp::VipsWarningCallback, nullptr);
    });
    if (length == 0) throw std::runtime_error("Input Bit Array is empty");
    sharp::InputDescriptor input;
    input.buffer = reinterpret_cast<char*>(const_cast<unsigned char*>(data));
    input.bufferLength = length;
    input.isBuffer = true;
    input.failOn = VIPS_FAIL_ON_ERROR;
    input.limitInputPixels = 0;
    if (op == 0) {
      Metadata meta;
      meta.input = &input;
      MetadataWorker(&meta).Execute();
      while (!sharp::VipsWarningPop().empty()) { /* metadata has no debug listener */ }
      if (!meta.err.empty()) throw std::runtime_error(sharp::TrimEnd(meta.err));
      out->width = meta.width; out->height = meta.height;
      out->format = g_strdup(meta.format.c_str()); out->space = g_strdup(meta.space.c_str());
      out->depth = g_strdup(meta.depth.c_str()); out->orientation = meta.orientation; out->pages = meta.pages;
      out->alpha = meta.hasAlpha;
      out->retained = (meta.exifLength > 0) | ((meta.xmpLength > 0) << 1)
        | ((meta.iptcLength > 0) << 2) | ((meta.iccLength > 0) << 3)
        | (int(meta.hasProfile) << 4) | ((meta.tifftagPhotoshopLength > 0) << 5)
        | ((!meta.comments.empty()) << 6) | ((meta.orientation > 0) << 7);
      return;
    }
    Pipeline pipe;
    pipe.input = &input;
    if (op == 1) {
      pipe.formatOut = "raw";
    } else if (op >= 2 && op <= 5) {
      pipe.formatOut = (op == 2 || op == 4) ? "jpeg" : "webp";
      pipe.width = width; pipe.height = height;
      pipe.withoutEnlargement = true;
      if (op <= 3) { pipe.canvas = sharp::Canvas::MAX; input.autoOrient = true; }
      pipe.jpegQuality = pipe.webpQuality = quality; pipe.webpEffort = effort;
    } else {
      throw std::runtime_error("Unknown raster operation");
    }
    PipelineWorker(&pipe).Execute();
    for (std::string warning = sharp::VipsWarningPop(); !warning.empty(); warning = sharp::VipsWarningPop()) {
      if (pipe.errUseWarning) pipe.err.append("\n").append(warning);
    }
    if (!pipe.err.empty()) throw std::runtime_error(sharp::TrimEnd(pipe.err));
    out->width = pipe.width; out->height = pipe.height;
    if (op != 1) {
      out->length = pipe.bufferOutLength; out->data = pipe.bufferOut; pipe.bufferOut = nullptr;
    }
  } catch (const std::exception& error) {
    out->error = g_strdup(error.what());
  } catch (...) {
    out->error = g_strdup("Unknown error");
  }
}
