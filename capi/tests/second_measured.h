/* A small second header with the same guarded types, as another ricemath library would ship. */
#ifndef SECOND_MEASURED_H
#define SECOND_MEASURED_H
#include <stdint.h>
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
#endif
