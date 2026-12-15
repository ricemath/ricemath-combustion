with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Roots;

package body Ricemath_Combustion_Flame is
   package F is new Ricemath_Combustion_Floats (Real);
   package R is new Ricemath_Combustion_Roots (Real);
   Ok : constant Status := (Success, 0, 0, "", "");

   function Moles
     (Name : String; Count : Natural; N : Real_Array; Total : out Real)
      return Status;
   function Check_T (Name : String; T, Lo, Hi : Real) return Status;
   function Search_Range
     (Species : Thermo_Array; Lo, Hi : out Real) return Status;

   function Moles
     (Name : String; Count : Natural; N : Real_Array; Total : out Real)
      return Status is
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
         return R.Invalid (Name, "the sum must be finite and greater than 0");
      end if;
      return Ok;
   end Moles;

   function Positive_Temperature (Name : String; T : Real) return Status
   is (if F.Is_Finite (T) and then T > 0.0
       then Ok
       else R.Invalid (Name, "must be finite and greater than 0"));

   function Check_T (Name : String; T, Lo, Hi : Real) return Status is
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

   --  Mode 0: H balance; 1: U balance; 2: preheat (the known temperature is
   --  t_flame of the products); 3: H balance with heat loss.
   function Solve
     (Thermo              : Thermo_Array;
      Reactants, Products : Real_Array;
      T_Known, Loss       : Real;
      Mode                : Natural;
      Value               : out Real) return Status;
   function Solve
     (Thermo              : Thermo_Array;
      Reactants, Products : Real_Array;
      T_Known, Loss       : Real;
      Mode                : Natural;
      Value               : out Real) return Status
   is
      Total, Lo, Hi, Target : Real;
      Name                  : constant String :=
        (if Mode = 2 then "t_flame" else "t_reactants");
      function Balance (T : Real; V : out Real; N : Real_Array) return Status
      is (if Mode = 1
          then Mixture_U_R (Thermo, N, T, V)
          else H_R (Thermo, N, T, V));
      function Evaluate (T : Real; V : out Real) return Status;
      function Evaluate (T : Real; V : out Real) return Status is
         S : constant Status :=
           Balance (T, V, (if Mode = 2 then Reactants else Products));
      begin
         V := V - Target;
         return S;
      end Evaluate;
      S0                    : constant Status :=
        Moles ("reactants", Thermo'Length, Reactants, Total);
      S1                    : constant Status :=
        (if S0.Kind = Success and then Mode = 2
         then Moles ("products", Thermo'Length, Products, Total)
         else S0);
      S2                    : constant Status :=
        (if S1.Kind = Success then Search_Range (Thermo, Lo, Hi) else S1);
      S3                    : constant Status :=
        (if S2.Kind = Success then Check_T (Name, T_Known, Lo, Hi) else S2);
      S4                    : constant Status :=
        (if S3.Kind = Success and then Mode /= 2
         then Moles ("products", Thermo'Length, Products, Total)
         else S3);
      S5                    : constant Status :=
        (if S4.Kind = Success and then Mode = 3 and then not F.Is_Finite (Loss)
         then R.Invalid ("heat_loss_r", "must be finite")
         else S4);
   begin
      Value := 0.0;
      Target := 0.0;
      if S5.Kind /= Success then
         return S5;
      end if;
      declare
         S : constant Status :=
           Balance
             (T_Known, Target, (if Mode = 2 then Products else Reactants));
      begin
         if S.Kind /= Success then
            return S;
         end if;
      end;
      Target := Target - Loss;
      return R.Root (Evaluate'Access, Lo, Hi, Value);
   end Solve;

   function Flame_Temperature_HP
     (Thermo      : Thermo_Array;
      Reactants   : Real_Array;
      T_Reactants : Real;
      Products    : Real_Array;
      Value       : out Real) return Status
   is (Solve (Thermo, Reactants, Products, T_Reactants, 0.0, 0, Value));

   function Flame_Temperature_UV
     (Thermo      : Thermo_Array;
      Reactants   : Real_Array;
      T_Reactants : Real;
      Products    : Real_Array;
      Value       : out Real) return Status
   is (Solve (Thermo, Reactants, Products, T_Reactants, 0.0, 1, Value));

   function Flame_Temperature_HP_Loss
     (Thermo      : Thermo_Array;
      Reactants   : Real_Array;
      T_Reactants : Real;
      Products    : Real_Array;
      Heat_Loss_R : Real;
      Value       : out Real) return Status
   is (Solve
         (Thermo, Reactants, Products, T_Reactants, Heat_Loss_R, 3, Value));

   function Preheat_Temperature_HP
     (Thermo              : Thermo_Array;
      Reactants, Products : Real_Array;
      T_Flame             : Real;
      Value               : out Real) return Status
   is (Solve (Thermo, Reactants, Products, T_Flame, 0.0, 2, Value));

   function Explosion_Pressure_Ratio
     (Reactants   : Real_Array;
      T_Reactants : Real;
      Products    : Real_Array;
      T_Products  : Real;
      Value       : out Real) return Status
   is
      Nr, Np : Real;
      S0     : constant Status :=
        Moles ("reactants", Reactants'Length, Reactants, Nr);
      S1     : constant Status :=
        (if S0.Kind = Success
         then Positive_Temperature ("t_reactants", T_Reactants)
         else S0);
      S2     : constant Status :=
        (if S1.Kind = Success
         then Moles ("products", Reactants'Length, Products, Np)
         else S1);
      S3     : constant Status :=
        (if S2.Kind = Success
         then Positive_Temperature ("t_products", T_Products)
         else S2);
   begin
      Value := 0.0;
      if S3.Kind = Success then
         Value := Np * T_Products / (Nr * T_Reactants);
      end if;
      return S3;
   end Explosion_Pressure_Ratio;
   function CJ_Detonation
     (Gamma, Q_RT : Real; Value : out Real_Array) return Status
   is
      H, Mach, M2, D, P, Rho, T : Real;
   begin
      Value := [others => 0.0];
      if not F.Is_Finite (Gamma) or else Gamma <= 1.0 then
         return R.Invalid ("gamma", "must be finite and > 1");
      elsif not F.Is_Finite (Q_RT) or else Q_RT < 0.0 then
         return R.Invalid ("q_rt", "must be finite and >= 0");
      end if;
      H := (Gamma * Gamma - 1.0) * Q_RT / (2.0 * Gamma);
      Mach := F.Sqrt (1.0 + H) + F.Sqrt (H);
      M2 := Mach * Mach;
      D := 1.0 + Gamma * M2;
      P := D / (Gamma + 1.0);
      Rho := (Gamma + 1.0) * M2 / D;
      T := P * D / ((Gamma + 1.0) * M2);
      Value := [Mach, P, Rho, T];
      if (for all V of Value => F.Is_Finite (V)) then
         return Ok;
      end if;
      return R.Missing ("the detonation state is not finite");
   end CJ_Detonation;
end Ricemath_Combustion_Flame;
