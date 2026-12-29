use std::{env, fs, path::{Path,PathBuf}, process::Command};

fn execute(command: &mut Command) -> String {
    let result = command.output().unwrap();
    assert!(result.status.success(), "{command:?}\n{}",String::from_utf8_lossy(&result.stderr));
    String::from_utf8(result.stdout).unwrap()
}
fn close(a:f64,b:f64,tol:f64) { assert!((a-b).abs() <= tol, "{a:.15} != {b:.15}"); }
fn legacy(text:&str) {
    let lines:Vec<_> = text.lines().collect();
    assert_eq!(lines.len(),5);
    let c3=440.0*2_f64.powf(-21.0/12.0);
    for (i,(n,r,note)) in [(1,"1/1","C3"),(3,"3/2","G3"),(9,"9/4","D4"),(27,"27/8","A4")].into_iter().enumerate() {
        let c:Vec<_>=lines[i].split(", ").collect();
        assert_eq!(c.len(),6);
        assert_eq!(c[0].split_whitespace().collect::<Vec<_>>(),["partial",&n.to_string()]);
        assert_eq!(c[1],format!("octave shift {:+}",-(i as i32)));
        assert_eq!((c[2],c[3]),(r,note));
        close(c[4].strip_suffix(" Hz").unwrap().parse().unwrap(),c3*n as f64/2_f64.powi(i as i32),0.000000501);
        close(c[5].strip_suffix(" cents").unwrap().parse().unwrap(),i as f64*(1200.0*1.5_f64.log2()-700.0),0.000000501);
    }
    assert_eq!(lines[4],"27/16 is the octave-reduced A3; 27/8 retains the rising stack at A4.");
}
fn routes(text:&str) {
    let lines:Vec<_>=text.lines().collect();
    assert_eq!(lines.len(),7);
    assert_eq!(lines[0],"Fifth × fourth = 2/1");
    assert_eq!(lines[1],"C⟨5⟩  partials [16, 24, 36, 54]  nearest MIDI [48, 55, 62, 69]");
    assert_eq!(lines[2],"A⟨4⟩  partials [54, 72, 96, 128]  nearest MIDI [69, 74, 79, 84]");
    assert_eq!(lines[3],"E5 ratios: octave-reduced relative to C");
    let c3=440.0*2_f64.powf(-21.0/12.0);
    let e5=440.0*2_f64.powf(7.0/12.0);
    let mut deviations=Vec::new();
    for (line,(n,r)) in lines[4..6].iter().zip([(80,"5/4"),(81,"81/64")]) {
        let c:Vec<_>=line.split_whitespace().collect();
        assert_eq!(c.len(),7);
        assert_eq!((c[0].parse::<usize>().unwrap(),c[1],c[2]),(n,"E5",r));
        assert_eq!((c[4],c[6]),("Hz","cents"));
        let hz:f64=c[3].parse().unwrap();
        let cents:f64=c[5].parse().unwrap();
        let physical=c3*n as f64/16.0;
        close(hz,physical,0.000000501);
        close(cents,1200.0*(physical/e5).log2(),0.000000501);
        assert_eq!((69.0+12.0*(physical/440.0).log2()).round() as i32,76);
        deviations.push(cents);
    }
    assert!(deviations[0]<0.0 && deviations[1]>0.0);
    let comma=1200.0*(81_f64/80.0).log2();
    close(deviations[1]-deviations[0],comma,0.00000101);
    assert_eq!(lines[6],format!("Comma 81/80 ({comma:.6} cents); reverse 80/81"));
    // Independent partial and register facts behind the printed stacks.
    for (partials,(n,d)) in [([16,24,36,54],(3,2)),([54,72,96,128],(4,3))] {
        for p in partials.windows(2) { assert_eq!(p[1]*d,p[0]*n); }
    }
    assert_eq!(3_u64.pow(3)*4_u64.pow(3),8*2_u64.pow(3)*3_u64.pow(3));
}

fn cargo(toolchain:&str,manifest:&Path,target:&Path,patch:&str) -> Command {
    let mut c=Command::new("cargo");
    c.arg(format!("+{toolchain}")).args(["run","--offline","--locked","--quiet","--manifest-path"]).arg(manifest).args(["--config",patch]).env("CARGO_TARGET_DIR",target);
    c
}
fn main() {
    let root=PathBuf::from(env::var("SOL04_REVIEW_ROOT").unwrap());
    let mt=PathBuf::from("/Users/oubiwann/lab/music-comp/mt-rs");
    let provider=root.join("package-target/package/music-comp-discrete-maths-0.2.0");
    let patch=format!("patch.crates-io.music-comp-discrete-maths.path={:?}",provider.to_str().unwrap());
    let client=root.join("client/Cargo.toml");
    let git=execute(Command::new("git").arg("-C").arg(&mt).args(["show","13b9dbecbbfdb3a12e9c7156bab5f1d6bb5bfd86:crates/mt/examples/pure_fifths.rs"]));
    fs::create_dir_all(root.join("client/src/bin")).unwrap();
    fs::write(root.join("client/src/bin/baseline_fifths.rs"),git).unwrap();
    fs::copy("/Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/planning/project04-acoustics/artifacts/harmonics-review/main.rs",root.join("client/src/bin/original_study.rs")).unwrap();
    let tree=execute(Command::new("cargo").args(["+1.95.0","tree","--offline","--locked","--manifest-path"]).arg(mt.join("Cargo.toml")).args(["--config",&patch,"-i","music-comp-discrete-maths"]));
    assert_eq!(tree.lines().filter(|l|l.starts_with("music-comp-discrete-maths v")).count(),1);
    assert!(tree.contains(provider.to_str().unwrap()));
    fs::write(root.join("consumer-provider-tree.txt"),tree).unwrap();
    let mut transcript=String::new();
    for compiler in ["1.95.0","1.91.0"] {
        for release in [false,true] {
            let profile=if release {"release"} else {"debug"};
            let target=root.join(format!("consumer-{compiler}-target"));
            let mut baseline_command=cargo(compiler,&client,&target,&patch);
            baseline_command.args(["--bin","baseline_fifths"]);
            if release {baseline_command.arg("--release");}
            let baseline=execute(&mut baseline_command);
            legacy(&baseline);
            fs::write(root.join(format!("baseline-fifths-{compiler}-{profile}.txt")),&baseline).unwrap();
            for example in ["pure_fifths","two_routes_to_e","periodic_harmonics"] {
                let mut command=cargo(compiler,&mt.join("Cargo.toml"),&target,&patch);
                command.args(["-p","music-comp-mt","--example",example]);
                if release {command.arg("--release");}
                let output=execute(&mut command);
                match example {
                    "pure_fifths"=>{legacy(&output);assert_eq!(output.as_bytes(),baseline.as_bytes());},
                    "two_routes_to_e"=>routes(&output),
                    _=>{
                        let lines:Vec<_>=output.lines().collect();
                        assert_eq!(lines.len(),2);
                        for (line,(hz,selected,label,period)) in lines.iter().zip([(76_f64,75_f64,"fifth",-1),(180.0,200.0,"root",1)]) {
                            let expected=format!("{hz:.3} Hz -> {selected:.3} Hz, {label} period {period} ({:+.6} cents)",1200.0*(hz/selected).log2());
                            assert_eq!(line.trim(),expected);
                        }
                    }
                }
                fs::write(root.join(format!("{example}-{compiler}-{profile}.txt")),&output).unwrap();
                transcript.push_str(&format!("{compiler} {profile} actual {example}: independently parsed and passed\n"));
            }
            let mut study=cargo(compiler,&client,&target,&patch);
            study.args(["--bin","original_study"]);
            if release {study.arg("--release");}
            let output=execute(&mut study);
            assert!(output.contains("8619 signed two-step compositions"));
            fs::write(root.join(format!("original-study-{compiler}-{profile}.txt")),&output).unwrap();
            transcript.push_str(&format!("{compiler} {profile} existing public study: 8619 transport compositions and musical/exact reference checks passed\n"));
        }
    }
    fs::write(root.join("consumer-result.txt"),&transcript).unwrap();
    print!("{transcript}");
}
