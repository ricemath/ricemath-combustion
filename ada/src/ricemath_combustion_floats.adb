with Interfaces;
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Unchecked_Conversion;

package body Ricemath_Combustion_Floats is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Decode is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   function Nan return Real
   is (Real (Decode (16#7FF8_0000_0000_0000#)));
   function Infinity return Real
   is (Real (Decode (16#7FF0_0000_0000_0000#)));
   function Sqrt (Value : Real) return Real
   is (if Value < 0.0 then Nan else Math.Sqrt (Value));
   function Exp (Value : Real) return Real
   is (Math.Exp (Value));
   function Ln (Value : Real) return Real
   is (if Value = 0.0
       then -Infinity
       elsif Value < 0.0
       then Nan
       else Math.Log (Value));
   function Powf (Value, Power : Real) return Real
   is (if Value < 0.0 and then Power = Real'Truncation (Power)
       then
         (if Real'Remainder (Power, 2.0) = 0.0
          then Math."**" (-Value, Power)
          else -Math."**" (-Value, Power))
       elsif Value = 0.0 and then Power = 0.0
       then 1.0
       elsif Value < 0.0
       then Nan
       elsif Value = 0.0 and then Power < 0.0
       then Infinity
       else Math."**" (Value, Power));
   function Cbrt (Value : Real) return Real
   is (if Value = 0.0
       then Value
       else Real'Copy_Sign (Math.Exp (Math.Log (abs Value) / 3.0), Value));

   function Exp_M1 (Value : Real) return Real is
      Term : Real := Value;
      Sum  : Real := Value;
   begin
      if abs Value > 0.5 then
         return Math.Exp (Value) - 1.0;
      end if;
      --  The series avoids subtraction of nearly equal values.
      for K in 2 .. Real'Machine_Mantissa loop
         Term := Term * (Value / Real (K));
         declare
            Next : constant Real := Sum + Term;
         begin
            exit when Next = Sum;
            Sum := Next;
         end;
      end loop;
      return Sum;
   end Exp_M1;

   function Ln_1p (Value : Real) return Real is
      Sum : constant Real := 1.0 + Value;
   begin
      if Value = -1.0 then
         return -Infinity;
      elsif Value < -1.0 then
         return Nan;
      elsif Sum = 1.0 then
         return Value;
      elsif abs Value < 0.5 then
         --  Correct the rounding in the addition of one.
         return Math.Log (Sum) * (Value / (Sum - 1.0));
      else
         return Math.Log (Sum);
      end if;
   end Ln_1p;
end Ricemath_Combustion_Floats;
