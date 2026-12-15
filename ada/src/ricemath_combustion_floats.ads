generic
   type Real is digits <>;
   --  Native floating point math is outside SPARK.
package Ricemath_Combustion_Floats with SPARK_Mode => Off is
   Epsilon         : constant Real := Real'Model_Epsilon;
   Max_Value       : constant Real := Real'Last;
   Min_Positive    : constant Real := Real'Model_Small;
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;
   function Nan return Real;
   function Infinity return Real;
   function From_F64 (Value : Long_Float) return Real
   is (Real (Value));
   function To_F64 (Value : Real) return Long_Float
   is (Long_Float (Value));
   function Absolute (Value : Real) return Real
   is (abs Value);
   function Is_Nan (Value : Real) return Boolean
   is (Value /= Value);
   function Is_Finite (Value : Real) return Boolean
   is (Value >= -Real'Last and then Value <= Real'Last);
   function Sqrt (Value : Real) return Real;
   function Cbrt (Value : Real) return Real;
   function Powf (Value, Power : Real) return Real;
   function Exp (Value : Real) return Real;
   function Exp_M1 (Value : Real) return Real;
   function Ln (Value : Real) return Real;
   function Ln_1p (Value : Real) return Real;

end Ricemath_Combustion_Floats;
