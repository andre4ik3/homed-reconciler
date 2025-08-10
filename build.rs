fn main() {
    varlink_generator::cargo_build_tosource("src/systemd/io.systemd.varlink", false);
    varlink_generator::cargo_build_tosource("src/systemd/io.systemd.UserDatabase.varlink", false);
}
