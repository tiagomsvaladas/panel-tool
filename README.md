An egui Rust airfoil simulation tool using 2nd-order vortex sheets (linearly varying strength) to predict lift, pitching moment, and pressure distribution.

The project can be accessed and executed in a web build provided in this repository's GitHub page, though, performance may be slower than the native build.
[tiagomsvaladas.github.io/panel-tool/](https://tiagomsvaladas.github.io/panel-tool/)
## Theory
The program uses linearly varying vortex sheet's as panels to discretize a normalized airfoil.
A normalized airfoil is taken to be an airfoil with the leading edge at (0, 0), trailing edge at (1, 0), defined counter-clockwise and with the first collocation point coincident with the last one (being the trailing edge, duplicated).

The panel method is based on potential flow, which satisfies Laplace's equation. This means that the solutions to potential flow can be added individually to get the solution of the global contributions.

Since the velocity a panel contributes to a point is linear in its $\gamma$, it can be factored out from its velocity function, and since a vortex sheet is a potential flow generator, the velocities can also be added to form a linear system of equations $Ax = b$.
In this case, the condition of total vanishing upwash in every panel is used so there is no flow penetrating the airfoil, and the total upwash has contributions from every panel and the free-stream, which depends on $\alpha$. This gives $n$ equations, where $n$ is the number of panels, but, with linearly varying panels, there is $n+1$ unknown $\gamma$. The Kutta condition allows to add $1$ more equation in its discrete form:
$$
\gamma_0 + \gamma_n = 0
$$
For a *finite-angle sharp edge*, the Kutta condition ensures that the stagnation point is fixed at the trailing edge and that the flow leaves the airfoil smoothly.

With the values of $\gamma_i$ figured out, the velocity at any point can be calculated using the velocity function of the vortex sheet. With the tangential velocity at the panel's midpoint, its coefficient of pressure can be calculated using Bernoulli's equation, which is valid everywhere in potential flow:
$$
C_p = 1 - \frac{V_t^2}{V_{\infty}^2}
$$
The integration of the pressure force coefficient in the $x$ and $y$ direction along the airfoil's surface gives $C_x$ and $C_y$, which, with a rotation by $\alpha$, gives $C_L$ and $C_D$. In a perfect potential flow simulation, $C_D = 0$, as potential flow is intrinsically inviscid and drag is intrinsically linked due to viscosity.

## How to build
### Native build
Clone the repository and run `cargo build` in the top folder, **cargo** should download the dependencies and compile the project automatically. When it's finished, `cargo run`, to execute. For the final build, use the `-r` flag, `cargo build -r` and `cargo run -r`.
### Web build
The `wasm`target and `trunk`are required to compile the project.
`wasm`: `rustup target add wasm32-unknown-unknown`
`trunk`: `cargo install --locked trunk`

Then, build with `trunk serve`, which should give a *localhost* link the console for opening the application.

## How to use
### Creating an airfoil
Inside the interface, there are 2 ways to create an airfoil. It's important to note that both methods will always produce an airfoil such that the first and last nodes are equal to the trailing edge, forcing a **sharp** airfoil, required for the Kutta condition.
#### Using a 4-digit NACA code
The 4-digit NACA code standard can be used to create an airfoil. The airfoil created will always have a sharp trailing edge. The number of collocation points can also be specified.
#### File importing
A file with already defined collocation points can be read, either in *Selig* or *Lednicer* format. The points will always be passed through a conversion process to ensure a normalized airfoil and a **sharp** edge.
#### Simulation types
You can do both a single run, with just a single angle of attack, or a batch run, with - a uniformly discretized array of various angles of attack, from a minimum to a maximum, with a control for the number of points.
Both types produce the same results, that can be viewed in the table at the bottom of the program.
Clicking a row will also show the pressure coefficient map for that specific run.
### Export
Exporting to a file exports a matrix of the airfoil coefficients as a function of the angle of attack, as well as, for each angle of attack, the nodes and their circulations, and the panels' midpoints and their pressure coefficient.
## Results
The coefficients are per unit span, as this is a 2D wing simulation
$\alpha$ is always provided to the user in degrees. 
$C_L$ is calculated as expected.
$C_M$ follows the quarter chord $(0.25, 0)$ point of reference, with nose-up rotation positive. 
$C_D$ is **not** a calculated drag. It is a heuristic used to measure the quality of the results. Potential flow should *not* have any form of drag.

The $C_P$ for every panel and the $\gamma$ for every collocation point can be seen in the exported file.
## Validity
To validate the results, the easiest way is to compare the results directly with thin-airfoil theory, which can help validate the $C_L$ given. Unit checks based on this can be seen in the project. *XFLR5* was also used to validate the results.

## Future improvements
The feature this program lacks most is drag calculation. Most commonly, this is done through integrating a boundary layer through the surface of the airfoil and with iterative algorithms.
In the future, I hope I can implement this feature.

## Sources:
- Hayashibara, Shigeo. C-4: Panel Methods. eaglepubs.erau.edu, https://eaglepubs.erau.edu/compsimforaero/chapter/c-4/. Accessed 20 Dec. 2026.
- “AERO 301 - Vortex Panel Method.” YouTube, http://www.youtube.com/playlist?list=PLDWIbftegxw0_F7k1m0W5wCepgOF15y4k. Accessed 20 Dec. 2026.
- White, Frank M. Fluid Mechanics. 6th ed, McGraw-Hill, 2009. Mcgraw-Hill Series in Mechanical Engineering.
- NACA 4 Digit Airfoil Generator (NACA 2412 AIRFOIL). http://airfoiltools.com/airfoil/naca4digit. Accessed 20 Dec. 2026.