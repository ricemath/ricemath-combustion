with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Roots;

package body Ricemath_Combustion_Flame is
   package F is new Ricemath_Combustion_Floats (Real);
   package R is new Ricemath_Combustion_Roots (Real);
   Ok : constant Status := (Success, 0, 0, "", "");

   function Moles
     (Name  : String;
      Count : Natural;
      N     : Real_Array;
      Total : out Real) return Status
   is
   begin
      Total := 0.0;
      if N'Length /= Count then
         return R.Invalid (Name, "must have one value for each species");
      end if;
      for V of N loop
         if not F.Is_Finite (V) or else V < 0.0 then
            return
              R.Invalid (Name, "each value must be finite and at least 0");
         end if;
         Total := Total + V;
      end loop;
      if not F.Is_Finite (Total) or else Total <= 0.0 then
         return
           R.Invalid (Name, "the sum must be finite and greater than 0");
      end if;
      return Ok;
   end Moles;

   function Positive_Temperature (Name : String; T : Real) return Status
   is (if F.Is_Finite (T) and then T > 0.0
       then Ok
       else R.Invalid (Name, "must be finite and greater than 0"));

   function Check_T
     (Name : String; T, Lo, Hi : Real) return Status
   is
      S : constant Status := Positive_Temperature (Name, T);
   begin
      if S.Kind = Success and then (T < Lo or else T > Hi) then
         return (Out_Of_Range, Name'Length, 0, Name, "");
      end if;
      return S;
   end Check_T;

   function Search_Range
     (Species : Thermo_Array; Lo, Hi : out Real) return Status
   is
      A, B : Real;
   begin
      Lo := -Real'Last;
      Hi := Real'Last;
      for Sp of Species loop
         T_Range (Sp.all, A, B);
         Lo := Real'Max (Lo, A);
         Hi := Real'Min (Hi, B);
      end loop;
      if Species'Length = 0 or else not (Lo < Hi) then
         return
           R.Missing ("the temperature ranges of the species do not overlap");
      end if;
      return Ok;
   end Search_Range;

   function Mixture_U_R
     (Thermo : Thermo_Array; N : Real_Array; T : Real; Value : out Real)
      return Status
   is
      H     : Real;
      Total : Real := 0.0;
      S     : constant Status := H_R (Thermo, N, T, H);
   begin
      Value := 0.0;
      if S.Kind /= Success then
         return S;
      end if;
      for V of N loop
         Total := Total + V;
      end loop;
      Value := H - Total * T;
      return Ok;
   end Mixture_U_R;

   --  Mode 0: H balance; 1: U balance; 2: preheat (reactants and products
   --  swap roles, t_flame is the known temperature).
   function Solve
     (Thermo        : Thermo_Array;
      Known, Other  : Real_Array;
      T_Known, Loss : Real;
      Mode          : Natural;
      Value         : out Real) return Status;
   function Solve
     (Thermo        : Thermo_Array;
      Known, Other  : Real_Array;
      T_Known, Loss : Real;
      Mode          : Natural;
      Value         : out Real) return Status
   is
      Total, Lo, Hi, Target : Real;
      Name   : constant String := (if Mode = 2 then "t_flame" else "t_reactants");
      First  : constant String := (if Mode = 2 then "products" else "reactants");
      Second : constant String := (if Mode = 2 then "reactants" else "products");
      function Balance (T : Real; V : out Real; N : Real_Array) return Status
      is (if Mode = 1
          then Mixture_U_R (Thermo, N, T, V)
          else H_R (Thermo, N, T, V));
      function Evaluate (T : Real; V : out Real) return Status;
      function Evaluate (T : Real; V : out Real) return Status is
         S : constant Status := Balance (T, V, Other);
      begin
         V := V - Target;
         return S;
      end Evaluate;
      S : Status := Moles (First, Thermo'Length, Known, Total);
   begin
      Value := 0.0;
      Target := 0.0;
      if S.Kind = Success and then Mode = 2 then
         S := Moles (Second, Thermo'Length, Other, Total);
      end if;
      if S.Kind = Success then
         S := Search_Range (Thermo, Lo, Hi);
      end if;
      if S.Kind = Success then
         S := Check_T (Name, T_Known, Lo, Hi);
      end if;
      if S.Kind = Success and then Mode /= 2 then
         S := Moles (Second, Thermo'Length, Other, Total);
      end if;
      if S.Kind = Success and then Mode = 3 and then not F.Is_Finite (Loss)
      then
         S := R.Invalid ("heat_loss_r", "must be finite");
      end if;
      if S.Kind = Success then
         S := Balance (T_Known, Target, Known);
      end if;
      if S.Kind /= Success then
         return S;
      end if;
      Target := Target - Loss;
      return R.Root (Evaluate'Access, Lo, Hi, Value);
   end Solve;
