with Ricemath_Combustion;

generic
   type Real is digits <>;
   with package Data is new Ricemath_Combustion.Numerics (Real);
   --  Floating point elimination preserves the Rust operation order outside SPARK.
package Ricemath_Combustion_Linalg with SPARK_Mode => Off is
   --  Solve A*x=b in place by first-largest partial pivoting; no units.
   --  Check a (n*n finite entries, n>=1), then b (n finite entries).
   --  Invalid_Input names a or b; Singular reports a zero or NaN pivot.
   function Solve_Dense
     (N : Natural; A, B : in out Data.Real_Array)
      return Ricemath_Combustion.Status;
end Ricemath_Combustion_Linalg;
