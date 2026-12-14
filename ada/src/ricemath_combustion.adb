package body Ricemath_Combustion
  with SPARK_Mode => On
is
   function Message (Fault : Error) return String is
   begin
      case Fault.Kind is
         when Success        =>
            return "";

         when Invalid_Input  =>
            return "invalid input " & Fault.Name.all & ": " & Fault.Reason.all;

         when Out_Of_Range   =>
            return
              Fault.Name.all
              & " is outside the temperature range of the species data";

         when No_Solution    =>
            return "no solution: " & Fault.Reason.all;

         when No_Convergence =>
            declare
               Image : constant String :=
                 Iteration_Count'Image (Fault.Iterations);
            begin
               return
                 "no convergence after "
                 & Image (2 .. Image'Last)
                 & " iterations";
            end;

         when Singular       =>
            return "the linear system is singular";
      end case;
   end Message;

   package body Numerics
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
   end Numerics;
end Ricemath_Combustion;
