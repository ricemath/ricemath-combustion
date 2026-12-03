# Copyright (c) 2026 Kevin J. Rice
"""Print the same computations and diagnostics as the C example."""

import sys

import ricemath_combustion as api

a = [2.0, 0.0, 0.0, 4.0]
b = [6.0, 8.0]
api.solve_dense(2, a, b)
sys.stdout.write(f"solve_dense = {b[0]:.15g}, {b[1]:.15g}\n")
sys.stdout.write(f"equilibrium_work_len = {api.equilibrium_work_len(1, 2):d}\n")
ratio = api.explosion_pressure_ratio([1.0, 2.0], 300.0, [2.0, 2.0], 1200.0)
sys.stdout.write(f"explosion_pressure_ratio = {ratio:.15g}\n")
velocity = api.characteristic_velocity(1.4, 287.0, 3000.0)
sys.stdout.write(f"characteristic_velocity = {velocity:.15g}\n")
rate = api.arrhenius_rate_f32(1.0e6, 0.5, 1000.0, 800.0)
sys.stdout.write(f"arrhenius_rate_f32 = {rate:.6g}\n")
try:
    api.characteristic_velocity(1.0, 287.0, 3000.0)
except vars(api)["InvalidInput"] as error:
    sys.stdout.write(
        f"error: code={error.status:d} kind={error.kind:d} name={error.kind_name} "
        f"position={error.position:d} field={error.name} reason={error.reason}\n"
    )
