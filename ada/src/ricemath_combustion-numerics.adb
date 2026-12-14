with Ada.Unchecked_Conversion;
with Interfaces;

package body Ricemath_Combustion.Numerics
  with SPARK_Mode => Off
is
   --  IEEE special values need representation operations outside SPARK.
   function To_Float is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
   function To_Double is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function NaN return Real is
   begin
      if Real'Size = 32 then
         return Real (To_Float (16#7FC0_0000#));
      else
         return Real (To_Double (16#7FF8_0000_0000_0000#));
      end if;
   end NaN;

   function Is_Nan (Value : Real) return Boolean is
   begin
      return Value /= Value;
   end Is_Nan;
end Ricemath_Combustion.Numerics;
