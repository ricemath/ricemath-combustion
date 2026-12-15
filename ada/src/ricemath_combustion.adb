package body Ricemath_Combustion
  with SPARK_Mode => On
is
   function Error_Text (Value : Status) return String
   is (case Value.Kind is
         when Success        => "",
         when Invalid_Input  =>
           "invalid input " & Value.Name & ": " & Value.Reason,
         when Out_Of_Range   =>
           Value.Name
           & " is outside the temperature range of the species data",
         when No_Solution    => "no solution: " & Value.Reason,
         when No_Convergence =>
           (declare
              Image : constant String := Value.Iterations'Image;
            begin
              "no convergence after "
              & Image (Image'First + 1 .. Image'Last)
              & " iterations"),
         when Singular       => "the linear system is singular");
end Ricemath_Combustion;
