/**
 * 转码选项定义
 */

export const formatOptions = [
  { label: 'MP4 (.mp4)', value: 'mp4' },
  { label: 'MKV (.mkv)', value: 'mkv' },
  { label: 'WebM (.webm)', value: 'webm' },
  { label: 'MOV (.mov)', value: 'mov' },
  { label: 'TS (.ts)', value: 'ts' }
]

export const videoEncoderOptions = [
  { label: 'H.264 (libx264)', value: 'libx264' },
  { label: 'H.265/HEVC (libx265)', value: 'libx265' },
  { label: 'VP9 (libvpx-vp9)', value: 'libvpx-vp9' },
  { label: 'AV1 (libaom)', value: 'libaom-av1' },
  { label: 'AV1 (SVT-AV1)', value: 'libsvtav1' },
  { label: 'H.264 (NVENC)', value: 'h264_nvenc' },
  { label: 'H.265 (NVENC)', value: 'hevc_nvenc' },
  { label: 'H.264 (QSV)', value: 'h264_qsv' },
  { label: 'H.265 (QSV)', value: 'hevc_qsv' },
  { label: '复制 (不重编码)', value: 'copy' }
]

export const presetOptions = [
  { label: 'ultrafast (最快)', value: 'ultrafast' },
  { label: 'superfast', value: 'superfast' },
  { label: 'veryfast', value: 'veryfast' },
  { label: 'faster', value: 'faster' },
  { label: 'fast', value: 'fast' },
  { label: 'medium (默认)', value: 'medium' },
  { label: 'slow', value: 'slow' },
  { label: 'slower', value: 'slower' },
  { label: 'veryslow (最慢/最佳质量)', value: 'veryslow' }
]

export const rateControlOptions = [
  { label: 'CRF (恒定质量)', value: 'crf' },
  { label: 'CBR (恒定码率)', value: 'cbr' },
  { label: 'VBR (可变码率)', value: 'vbr' }
]

export const pixelFormatOptions = [
  { label: 'YUV 4:2:0 8-bit', value: 'yuv420p' },
  { label: 'YUV 4:2:2 8-bit', value: 'yuv422p' },
  { label: 'YUV 4:4:4 8-bit', value: 'yuv444p' },
  { label: 'YUV 4:2:0 10-bit', value: 'yuv420p10le' },
  { label: 'YUV 4:2:2 10-bit', value: 'yuv422p10le' },
  { label: 'YUV 4:4:4 10-bit', value: 'yuv444p10le' }
]

export const audioEncoderOptions = [
  { label: 'AAC', value: 'aac' },
  { label: 'Opus', value: 'libopus' },
  { label: 'MP3', value: 'libmp3lame' },
  { label: 'FLAC (无损)', value: 'flac' },
  { label: '复制 (不重编码)', value: 'copy' }
]

export const scaleAlgorithmOptions = [
  { label: 'Lanczos (推荐)', value: 'lanczos' },
  { label: 'Bicubic', value: 'bicubic' },
  { label: 'Bilinear', value: 'bilinear' },
  { label: 'Spline', value: 'spline' },
  { label: 'Neighbor (最近邻)', value: 'neighbor' }
]

export const colorSpaceOptions = [
  { label: 'BT.709 (标准高清)', value: 'bt709' },
  { label: 'BT.2020 NCL (HDR)', value: 'bt2020nc' },
  { label: 'SMPTE 170M (NTSC)', value: 'smpte170m' }
]

export const colorTransferOptions = [
  { label: 'BT.709', value: 'bt709' },
  { label: 'PQ (HDR10)', value: 'smpte2084' },
  { label: 'HLG', value: 'arib-std-b67' },
  { label: 'sRGB', value: 'srgb' }
]

export const deinterlaceModeOptions = [
  { label: 'Yadif', value: 'yadif' },
  { label: 'Bwdif (更好)', value: 'bwdif' }
]

export const sampleRateOptions = [
  { label: '44100 Hz', value: 44100 },
  { label: '48000 Hz', value: 48000 },
  { label: '96000 Hz', value: 96000 }
]

export const channelOptions = [
  { label: '单声道', value: 1 },
  { label: '立体声', value: 2 },
  { label: '5.1 环绕', value: 6 }
]
