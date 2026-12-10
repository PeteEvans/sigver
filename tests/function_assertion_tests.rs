/// The delivered tests prove we can construct types with macros attached. As errors are flagged at
/// compile time we can't run when there are problems. So the actual tests don't do any useful work!
/// Testing is therefor manual and leads to compilation errors which are manually checked to indicate
/// problems.
/// The various `tests` are more about checking the various types can be used and are actually the
/// type and method definitions.
use std::rc::Rc;
use std::sync::{Arc, Mutex};

struct TestParamA();
struct TestParamB {
    a: i32,
    b: String,
}
type TestParamC = TestParamA;

trait TraitD {
    fn null(&self);
}

impl TraitD for TestParamA {
    fn null(&self) {
        todo!()
    }
}

trait TraitE {
    fn who_me(&self);
}

struct TestClass {}
impl TestClass {
    #[sigver::assert(
        fn new_with(_a: &TestParamA, _b: &TestParamB, _c: &TestParamC, _d: i32) -> TestClass{}
    )]
    fn new_with(
        _a: &mut TestParamA,
        _b: &Arc<Mutex<TestParamB>>,
        _c: Rc<TestParamC>,
        _d: i32,
    ) -> TestClass {
        TestClass {}
    }

    #[sigver::assert(pub(crate) fn new() -> TestClass{})]
    pub(crate) fn new() -> TestClass {
        TestClass {}
    }

    #[sigver::assert(pub fn get_a(self) -> TestParamA{})]
    pub fn get_a(&self) -> TestParamA {
        TestParamA()
    }

    #[sigver::assert(pub fn set_a(_a: TestParamA){})]
    pub fn set_a(_a: &TestParamA) {
        eprintln!("set_a");
    }

    #[sigver::assert(pub fn set_a_with_path(_a: TestParamB){})]
    pub fn set_a_with_path(_a: &crate::TestParamB) {
        todo!()
    }

    #[sigver::assert(pub fn set_d(_a: &dyn TraitD) -> TraitD{})]
    pub fn set_d(_a: &dyn TraitD) -> &Arc<impl TraitD> {
        todo!() as &Arc<TestParamA>
    }

    #[sigver::assert(pub fn set_d_with_comments(_a: &dyn TraitD) -> TraitD{})]
    /// Some docs that don't stop it working and other attributes
    #[allow(anonymous_parameters)]
    pub fn set_d_with_comments(_a: &dyn TraitD) -> &Arc<impl TraitD> {
        todo!() as &Arc<TestParamA>
    }
}

#[test]
fn function_assertion_tests() {
    // Errors will be at compile time!
    eprintln!("OK");

    // But call some functions
    TestClass::set_a(&TestParamA());
    TestClass::new().get_a();
}
