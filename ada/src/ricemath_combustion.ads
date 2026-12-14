with Interfaces;

package Ricemath_Combustion
  with SPARK_Mode => On
is
   Version : constant String := "0.1.1";
   subtype Iteration_Count is Interfaces.Unsigned_32;
   type Status_Kind is
     (Success,
      Invalid_Input,
      Out_Of_Range,
      No_Solution,
      No_Convergence,
      Singular);

   --  Names and reasons are caller supplied strings. No error state is global.
   type Error
     (Kind          : Status_Kind := Success;
      Name_Length   : Natural := 0;
      Reason_Length : Natural := 0)
   is record
      Name   : String (1 .. Name_Length);
      Reason : String (1 .. Reason_Length);
      case Kind is
         when No_Convergence =>
            Iterations : Iteration_Count := 0;

         when others =>
            null;
      end case;
   end record;

   function Message (Fault : Error) return String
   with
     Pre =>
       Fault.Name_Length <= Natural'Last / 2 - 100
       and then Fault.Reason_Length <= Natural'Last / 2 - 100;

   type Batch_Error_Kind is (Length_Mismatch);
   type Batch_Error (Kind : Batch_Error_Kind := Length_Mismatch) is record
      Input  : Natural;
      Output : Natural;
   end record;
end Ricemath_Combustion;
