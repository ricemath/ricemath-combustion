with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Roots;

package body Ricemath_Combustion_Mixture is
   package F is new Ricemath_Combustion_Floats (Real);
   package R is new Ricemath_Combustion_Roots (Real);
   function Moles
     (Count : Natural; N : Real_Array; Total : out Real) return Status;
   function Moles
     (Count : Natural; N : Real_Array; Total : out Real) return Status is
   begin
      Total := 0.0;
      if N'Length /= Count then
         return R.Invalid ("n", "must have one value for each species");
      end if;
      for V of N loop
         if not F.Is_Finite (V) or else V < 0.0 then
            return R.Invalid ("n", "each value must be finite and at least 0");
         end if;
         Total := Total + V;
      end loop;
      if not F.Is_Finite (Total) or else Total <= 0.0 then
         return R.Invalid ("n", "the sum must be finite and greater than 0");
      end if;
      return (Success, 0, 0, "", "");
   end Moles;
   function Sum
     (Sp          : Thermo_Array;
      N           : Real_Array;
      T, Nt, Ln_P : Real;
      Kind        : Natural;
      Vout        : out Real) return Status;
   function Sum
     (Sp          : Thermo_Array;
      N           : Real_Array;
      T, Nt, Ln_P : Real;
      Kind        : Natural;
      Vout        : out Real) return Status
   is
      V : Real;
   begin
      Vout := 0.0;
      for J in Sp'Range loop
         declare
            Nj    : constant Real := N (N'First + J - Sp'First);
            Error : constant Status :=
              (if Kind = 0
               then Cp_R (Sp (J).all, T, V)
               elsif Kind = 1
               then H_RT (Sp (J).all, T, V)
               else S_R (Sp (J).all, T, V));
         begin
            if Error.Kind /= Success then
               return Error;
            end if;
            if Kind /= 2 then
               Vout := Vout + Nj * V;
            elsif Nj > 0.0 then
               Vout := Vout + Nj * (V - F.Ln (Nj / Nt) - Ln_P);
            end if;
         end;
      end loop;
      if Kind = 1 then
         Vout := T * Vout;
      end if;
      return (Success, 0, 0, "", "");
   end Sum;
   function Forward
     (Sp   : Thermo_Array;
      N    : Real_Array;
      T, P : Real;
      Kind : Natural;
      Vout : out Real) return Status;
   function Forward
     (Sp   : Thermo_Array;
      N    : Real_Array;
      T, P : Real;
      Kind : Natural;
      Vout : out Real) return Status
   is
      Nt, Ln_P : Real;
      Error    : constant Status := Moles (Sp'Length, N, Nt);
   begin
      Vout := 0.0;
      if Error.Kind /= Success then
         return Error;
      elsif not F.Is_Finite (T) or else T <= 0.0 then
         return R.Invalid ("t", "must be finite and greater than 0");
      elsif Kind = 2 and then (not F.Is_Finite (P) or else P <= 0.0) then
         return R.Invalid ("p_ratio", "must be finite and greater than 0");
      end if;
      Ln_P := (if Kind = 2 then F.Ln (P) else 0.0);
      return Sum (Sp, N, T, Nt, Ln_P, Kind, Vout);
   end Forward;
   function Mixture_Cp_R
     (Thermo : Thermo_Array; N : Real_Array; T : Real; Value : out Real)
      return Status
   is (Forward (Thermo, N, T, 1.0, 0, Value));
   function Mixture_H_R
     (Thermo : Thermo_Array; N : Real_Array; T : Real; Value : out Real)
      return Status
   is (Forward (Thermo, N, T, 1.0, 1, Value));
   function Mixture_S_R
     (Thermo     : Thermo_Array;
      N          : Real_Array;
      T, P_Ratio : Real;
      Value      : out Real) return Status
   is (Forward (Thermo, N, T, P_Ratio, 2, Value));
   function Inverse
     (Sp      : Thermo_Array;
      N       : Real_Array;
      Goal, P : Real;
      Is_S    : Boolean;
      Vout    : out Real) return Status;
   function Inverse
     (Sp      : Thermo_Array;
      N       : Real_Array;
      Goal, P : Real;
      Is_S    : Boolean;
      Vout    : out Real) return Status
   is
      Nt         : Real;
      Error      : constant Status := Moles (Sp'Length, N, Nt);
      Lo         : Real := -Real'Last;
      Hi         : Real := Real'Last;
      A, B, Ln_P : Real;
      function Evaluate (T : Real; V : out Real) return Status;
      function Evaluate (T : Real; V : out Real) return Status is
         S : constant Status :=
           (if Is_S
            then Sum (Sp, N, T, Nt, Ln_P, 2, V)
            else Mixture_H_R (Sp, N, T, V));
      begin
         V := V - Goal;
         return S;
      end Evaluate;
   begin
      Vout := 0.0;
      if Error.Kind /= Success then
         return Error;
      elsif not F.Is_Finite (Goal) then
         return R.Invalid ((if Is_S then "s_r" else "h_r"), "must be finite");
      elsif Is_S and then (not F.Is_Finite (P) or else P <= 0.0) then
         return R.Invalid ("p_ratio", "must be finite and greater than 0");
      end if;
      Ln_P := (if Is_S then F.Ln (P) else 0.0);
      for Sp of Sp loop
         T_Range (Sp.all, A, B);
         Lo := Real'Max (Lo, A);
         Hi := Real'Min (Hi, B);
      end loop;
      if Sp'Length = 0 or else not (Lo < Hi) then
         return
           R.Missing ("the temperature ranges of the species do not overlap");
      end if;
      return R.Root (Evaluate'Access, Lo, Hi, Vout);
   end Inverse;
   function Temperature_From_Enthalpy
     (Thermo : Thermo_Array; N : Real_Array; H_R : Real; Value : out Real)
      return Status
   is (Inverse (Thermo, N, H_R, 1.0, False, Value));
   function Temperature_From_Entropy
     (Thermo       : Thermo_Array;
      N            : Real_Array;
      S_R, P_Ratio : Real;
      Value        : out Real) return Status
   is (Inverse (Thermo, N, S_R, P_Ratio, True, Value));
end Ricemath_Combustion_Mixture;
