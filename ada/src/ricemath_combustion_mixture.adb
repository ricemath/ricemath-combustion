with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Roots;

package body Ricemath_Combustion_Mixture is
   use Ricemath_Combustion;
   use Data;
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
     (Thermo         : Thermo_Array;
      N              : Real_Array;
      T, Total, Ln_P : Real;
      Kind           : Natural;
      Value          : out Real) return Status;
   function Sum
     (Thermo         : Thermo_Array;
      N              : Real_Array;
      T, Total, Ln_P : Real;
      Kind           : Natural;
      Value          : out Real) return Status
   is
      V : Real;
   begin
      Value := 0.0;
      for J in Thermo'Range loop
         declare
            Nj    : constant Real := N (N'First + J - Thermo'First);
            function Call return Status;
            function Call return Status is
            begin
               case Kind is
                  when 0      =>
                     return Cp_R (Thermo (J).all, T, V);

                  when 1      =>
                     return H_RT (Thermo (J).all, T, V);

                  when others =>
                     return S_R (Thermo (J).all, T, V);
               end case;
            end Call;
            Error : constant Status := Call;
         begin
            if Error.Kind /= Success then
               return Error;
            end if;
            if Kind /= 2 then
               Value := Value + Nj * V;
            elsif Nj > 0.0 then
               Value := Value + Nj * (V - F.Ln (Nj / Total) - Ln_P);
            end if;
         end;
      end loop;
      if Kind = 1 then
         Value := T * Value;
      end if;
      return (Success, 0, 0, "", "");
   end Sum;
   function Forward
     (Thermo : Thermo_Array;
      N      : Real_Array;
      T, P   : Real;
      Kind   : Natural;
      Value  : out Real) return Status;
   function Forward
     (Thermo : Thermo_Array;
      N      : Real_Array;
      T, P   : Real;
      Kind   : Natural;
      Value  : out Real) return Status
   is
      Total : Real;
      Error : constant Status := Moles (Thermo'Length, N, Total);
   begin
      Value := 0.0;
      if Error.Kind /= Success then
         return Error;
      elsif not F.Is_Finite (T) or else T <= 0.0 then
         return R.Invalid ("t", "must be finite and greater than 0");
      elsif Kind = 2 and then (not F.Is_Finite (P) or else P <= 0.0) then
         return R.Invalid ("p_ratio", "must be finite and greater than 0");
      end if;
      return Sum (Thermo, N, T, Total, F.Ln (P), Kind, Value);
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
     (Thermo    : Thermo_Array;
      N         : Real_Array;
      Target, P : Real;
      Entropy   : Boolean;
      Value     : out Real) return Status;
   function Inverse
     (Thermo    : Thermo_Array;
      N         : Real_Array;
      Target, P : Real;
      Entropy   : Boolean;
      Value     : out Real) return Status
   is
      Total      : Real;
      Error      : constant Status := Moles (Thermo'Length, N, Total);
      Lo         : Real := -Real'Last;
      Hi         : Real := Real'Last;
      A, B, Ln_P : Real;
      function Evaluate (T : Real; V : out Real) return Status;
      function Evaluate (T : Real; V : out Real) return Status is
         S : constant Status :=
           (if Entropy
            then Sum (Thermo, N, T, Total, Ln_P, 2, V)
            else Mixture_H_R (Thermo, N, T, V));
      begin
         V := V - Target;
         return S;
      end Evaluate;
   begin
      Value := 0.0;
      if Error.Kind /= Success then
         return Error;
      elsif not F.Is_Finite (Target) then
         return
           R.Invalid ((if Entropy then "s_r" else "h_r"), "must be finite");
      elsif Entropy and then (not F.Is_Finite (P) or else P <= 0.0) then
         return R.Invalid ("p_ratio", "must be finite and greater than 0");
      end if;
      Ln_P := F.Ln (P);
      for Sp of Thermo loop
         T_Range (Sp.all, A, B);
         Lo := Real'Max (Lo, A);
         Hi := Real'Min (Hi, B);
      end loop;
      if Thermo'Length = 0 or else not (Lo < Hi) then
         return
           R.Missing ("the temperature ranges of the species do not overlap");
      end if;
      return R.Root (Evaluate'Access, Lo, Hi, Value);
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
