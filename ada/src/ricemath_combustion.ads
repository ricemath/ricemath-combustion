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

   --  Text borrows caller storage, as Rust borrows static strings.
   Empty_Text : aliased constant String := "";
   type Text is not null access constant String;
   type Error (Kind : Status_Kind := Success) is record
      Name   : Text := Empty_Text'Access;
      Reason : Text := Empty_Text'Access;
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
       Fault.Name'First = 1
       and then Fault.Reason'First = 1
       and then Fault.Name'Length <= Natural'Last / 2 - 100
       and then Fault.Reason'Length <= Natural'Last / 2 - 100;

   type Batch_Error_Kind is (Length_Mismatch);
   type Batch_Error (Kind : Batch_Error_Kind := Length_Mismatch) is record
      Input  : Natural;
      Output : Natural;
   end record;
end Ricemath_Combustion;
