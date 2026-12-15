with AUnit.Test_Fixtures;

--  Tests exercise floating point values outside SPARK.

package Fixture_Tests
  with SPARK_Mode => Off
is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Reader (Item : in out Fixture);
   procedure Helpers (Item : in out Fixture);
   procedure Replay (Item : in out Fixture);
   procedure Replay_Guards (Item : in out Fixture);
end Fixture_Tests;
