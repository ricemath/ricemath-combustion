with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Roots;

package body Ricemath_Combustion_Flame is
   package F is new Ricemath_Combustion_Floats (Real);
   package R is new Ricemath_Combustion_Roots (Real);
   Ok : constant Status := (Success, 0, 0, "", "");

   function Moles
     (Name : String; Count : Natural; N : Real_Array; Total : out Real)
      return Status;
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

   function Check_T (Name : String; T, Lo, Hi : Real) return Status;
   function Check_T (Name : String; T, Lo, Hi : Real) return Status is
      S : constant Status := Positive_Temperature (Name, T);
   begin
      if S.Kind = Success and then (T < Lo or else T > Hi) then
         return (Out_Of_Range, Name'Length, 0, Name, "");
      end if;
      return S;
   end Check_T;

   function Search_Range
     (Species : Thermo_Array; Lo, Hi : out Real) return Status;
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
     (Sp : Thermo_Array; N : Real_Array; T : Real; Value : out Real)
      return Status
   is
      H     : Real;
      Total : Real := 0.0;
      S     : constant Status := H_R (Sp, N, T, H);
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

   --  Root of the product H/R or U/R minus the reactant value.
   function Solve
     (Sp       : Thermo_Array;
      Nr, Np   : Real_Array;
      Tr       : Real;
      Internal : Boolean;
      Value    : out Real) return Status;
   function Solve
     (Sp       : Thermo_Array;
      Nr, Np   : Real_Array;
      Tr       : Real;
      Internal : Boolean;
      Value    : out Real) return Status
   is
      Total, Lo, Hi, Target : Real;
      function Balance (N : Real_Array; T : Real; V : out Real) return Status
      is (if Internal then Mixture_U_R (Sp, N, T, V) else H_R (Sp, N, T, V));
      function Evaluate (T : Real; V : out Real) return Status;
      function Evaluate (T : Real; V : out Real) return Status is
         S : constant Status := Balance (Np, T, V);
      begin
         V := V - Target;
         return S;
      end Evaluate;
      S0                    : constant Status :=
        Moles ("reactants", Sp'Length, Nr, Total);
      S1                    : constant Status :=
        (if S0.Kind = Success then Search_Range (Sp, Lo, Hi) else S0);
      S2                    : constant Status :=
        (if S1.Kind = Success
         then Check_T ("t_reactants", Tr, Lo, Hi)
         else S1);
      S3                    : constant Status :=
        (if S2.Kind = Success
         then Moles ("products", Sp'Length, Np, Total)
         else S2);
   begin
      Value := 0.0;
      if S3.Kind /= Success then
         return S3;
      end if;
      declare
         S : constant Status := Balance (Nr, Tr, Target);
      begin
         if S.Kind /= Success then
            return S;
         end if;
      end;
      return R.Root (Evaluate'Access, Lo, Hi, Value);
   end Solve;

   function Flame_Temperature_HP
     (Sp    : Thermo_Array;
      Nr    : Real_Array;
      Tr    : Real;
      Np    : Real_Array;
      Value : out Real) return Status
   is (Solve (Sp, Nr, Np, Tr, False, Value));

   function Flame_Temperature_HP_Loss
     (Sp          : Thermo_Array;
      Nr          : Real_Array;
      Tr          : Real;
      Np          : Real_Array;
      Heat_Loss_R : Real;
      Value       : out Real) return Status
   is
      Total, Lo, Hi, Target : Real;
      function Evaluate (T : Real; V : out Real) return Status;
      function Evaluate (T : Real; V : out Real) return Status is
         S : constant Status := H_R (Sp, Np, T, V);
      begin
         V := V - Target;
         return S;
      end Evaluate;
      S0                    : constant Status :=
        Moles ("reactants", Sp'Length, Nr, Total);
      S1                    : constant Status :=
        (if S0.Kind = Success then Search_Range (Sp, Lo, Hi) else S0);
      S2                    : constant Status :=
        (if S1.Kind = Success
         then Check_T ("t_reactants", Tr, Lo, Hi)
         else S1);
      S3                    : constant Status :=
        (if S2.Kind = Success
         then Moles ("products", Sp'Length, Np, Total)
         else S2);
      S4                    : constant Status :=
        (if S3.Kind /= Success
         then S3
         elsif not F.Is_Finite (Heat_Loss_R)
         then R.Invalid ("heat_loss_r", "must be finite")
         else Ok);
   begin
      Value := 0.0;
      if S4.Kind /= Success then
         return S4;
      end if;
      declare
         S : constant Status := H_R (Sp, Nr, Tr, Target);
      begin
         if S.Kind /= Success then
            return S;
         end if;
      end;
      Target := Target - Heat_Loss_R;
      return R.Root (Evaluate'Access, Lo, Hi, Value);
   end Flame_Temperature_HP_Loss;

   function Preheat_Temperature_HP
     (Sp : Thermo_Array; Nr, Np : Real_Array; T_Flame : Real; Value : out Real)
      return Status
   is
      Total, Lo, Hi, Target : Real;
      function Evaluate (T : Real; V : out Real) return Status;
      function Evaluate (T : Real; V : out Real) return Status is
         S : constant Status := H_R (Sp, Nr, T, V);
      begin
         V := V - Target;
         return S;
      end Evaluate;
      S0                    : constant Status :=
        Moles ("reactants", Sp'Length, Nr, Total);
      S1                    : constant Status :=
        (if S0.Kind = Success
         then Moles ("products", Sp'Length, Np, Total)
         else S0);
      S2                    : constant Status :=
        (if S1.Kind = Success then Search_Range (Sp, Lo, Hi) else S1);
      S3                    : constant Status :=
        (if S2.Kind = Success
         then Check_T ("t_flame", T_Flame, Lo, Hi)
         else S2);
   begin
      Value := 0.0;
      if S3.Kind /= Success then
         return S3;
      end if;
      declare
         S : constant Status := H_R (Sp, Np, T_Flame, Target);
      begin
         if S.Kind /= Success then
            return S;
         end if;
      end;
      return R.Root (Evaluate'Access, Lo, Hi, Value);
   end Preheat_Temperature_HP;

   function Flame_Temperature_UV
     (Sp    : Thermo_Array;
      Nr    : Real_Array;
      Tr    : Real;
      Np    : Real_Array;
      Value : out Real) return Status
   is (Solve (Sp, Nr, Np, Tr, True, Value));

   function Explosion_Pressure_Ratio
     (Nr : Real_Array; Tr : Real; Np : Real_Array; Tp : Real; Value : out Real)
      return Status
   is
      Total_R, Total_P : Real;
      S0               : constant Status :=
        Moles ("reactants", Nr'Length, Nr, Total_R);
      S1               : constant Status :=
        (if S0.Kind = Success
         then Positive_Temperature ("t_reactants", Tr)
         else S0);
      S2               : constant Status :=
        (if S1.Kind = Success
         then Moles ("products", Nr'Length, Np, Total_P)
         else S1);
      S3               : constant Status :=
        (if S2.Kind = Success
         then Positive_Temperature ("t_products", Tp)
         else S2);
   begin
      Value := 0.0;
      if S3.Kind = Success then
         Value := Total_P * Tp / (Total_R * Tr);
      end if;
      return S3;
   end Explosion_Pressure_Ratio;

   function CJ_Detonation
     (Gamma, Q_RT : Real; Value : out CJ_Values) return Status
   is
      One : constant Real := 1.0;
      Two : constant Real := 2.0;
   begin
      Value := (others => 0.0);
      if not (F.Is_Finite (Gamma) and then Gamma > One) then
         return R.Invalid ("gamma", "must be finite and > 1");
      end if;
      if not (F.Is_Finite (Q_RT) and then Q_RT >= 0.0) then
         return R.Invalid ("q_rt", "must be finite and >= 0");
      end if;
      declare
         H    : constant Real := (Gamma * Gamma - One) * Q_RT / (Two * Gamma);
         Mach : constant Real := F.Sqrt (One + H) + F.Sqrt (H);
         M2   : constant Real := Mach * Mach;
         D    : constant Real := One + Gamma * M2;
         P    : constant Real := D / (Gamma + One);
         Rho  : constant Real := (Gamma + One) * M2 / D;
         T    : constant Real := P * D / ((Gamma + One) * M2);
      begin
         if F.Is_Finite (Mach)
           and then F.Is_Finite (P)
           and then F.Is_Finite (Rho)
           and then F.Is_Finite (T)
         then
            Value := (Mach, P, Rho, T);
            return Ok;
         end if;
      end;
      return R.Missing ("the detonation state is not finite");
   end CJ_Detonation;
end Ricemath_Combustion_Flame;
