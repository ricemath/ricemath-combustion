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
              ""
              & Fault.Name.all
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
end Ricemath_Combustion;
