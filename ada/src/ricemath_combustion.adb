package body Ricemath_Combustion
  with SPARK_Mode => On
is
   function Error_Text (Value : Status) return String is
   begin
      case Value.Kind is
         when Success        =>
            return "";

         when Invalid_Input  =>
            return "invalid input " & Value.Name & ": " & Value.Reason;

         when Out_Of_Range   =>
            return
              Value.Name
              & " is outside the temperature range of the species data";

         when No_Solution    =>
            return "no solution: " & Value.Reason;

         when No_Convergence =>
            declare
               Image : constant String := Value.Iterations'Image;
            begin
               return
                 "no convergence after "
                 & Image (Image'First + 1 .. Image'Last)
                 & " iterations";
            end;

         when Singular       =>
            return "the linear system is singular";
      end case;
   end Error_Text;
end Ricemath_Combustion;
