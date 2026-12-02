use day10::get_manual;

fn main() {
    let manual = get_manual(day10::InputType::Test).expect("could not get manual");

    let (mut max_button_size, mut max_light_size, mut max_joltage_amount) = (0, 0, 0);
    for machine in manual.machines.iter() {
        max_button_size = max_button_size.max(machine.buttons.len());
        max_light_size = max_light_size.max(machine.lights.len());
        max_joltage_amount =
            max_joltage_amount.max(*machine.joltage_requirements.iter().max().unwrap());
    }
    println!(
        "Max button size: {}, Max light size: {}, Max joltage amount: {}",
        max_button_size, max_light_size, max_joltage_amount
    );
}
