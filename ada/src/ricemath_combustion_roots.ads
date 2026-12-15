with Ricemath_Combustion;

generic
   type Real is digits <>;
   --  Internal temperature searches use native floating point outside SPARK.
package Ricemath_Combustion_Roots with SPARK_Mode => Off is
   use Ricemath_Combustion;
   function Invalid (Name, Reason : String) return Status
   is (Invalid_Input, Name'Length, Reason'Length, Name, Reason);
   function Missing (Reason : String) return Status
   is (No_Solution, 0, Reason'Length, "", Reason);
   function Numerical (S : Status) return Boolean
   is (S.Kind in No_Convergence | Singular);
   type Evaluation is
     not null access function (T : Real; V : out Real) return Status;
   --  Illinois root on [A,B], in caller units. Propagate evaluation errors;
   --  No_Solution for no bracket, No_Convergence after 200 iterations.
   function Root
     (Evaluate :
        not null access function (T : Real; V : out Real) return Status;
      A, B     : Real;
      Value    : out Real) return Status;
   --  Walk from the midpoint, refine numerical failures, then use Root.
   --  Temperature is in K; errors propagate, or No_Solution at an edge.
   function Temperature_Root
     (Evaluate :
        not null access function (T : Real; V : out Real) return Status;
      Lo, Hi   : Real;
      Value    : out Real) return Status;
end Ricemath_Combustion_Roots;
