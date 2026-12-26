const circuits={
  'rc-lowpass':[
    ['double-c','Double the capacitor to 2 µF. How does the cutoff change?'],
    ['step','What is VOUT one time constant after the first rising edge?'],
    ['phase','What phase shift do you expect at the cutoff?'],
    ['gain','What is the output magnitude at ten times the cutoff for a 1 V AC input?']],
  'voltage-divider':[
    ['load','Add a 1 kΩ load from VOUT to ground. Predict VOUT.'],
    ['power','What power does each original resistor dissipate at 10 V DC?'],
    ['impedance','What output resistance does a load see with the source set to zero?'],
    ['ratio','Replace the top resistor with 2 kΩ. Predict the unloaded output.']],
  'half-wave-rectifier':[
    ['ripple','How often does the capacitor recharge at 50 Hz?'],
    ['discharge','Estimate the capacitor discharge time constant while the diode is off.'],
    ['reverse','What changes if the diode is reversed in the simulation?'],
    ['filter','Compare the simulated ripple with 100 µF and 220 µF.']],
  'custom-smd-rc':[
    ['footprint','Does changing only the resistor footprint affect ideal simulated cutoff?'],
    ['tolerance','How does a 5% increase in resistance affect the RC time constant?'],
    ['steady','What is the DC output after settling with a 1 V input?']],
  'hierarchical-divider':[
    ['trace','Which two resistors set the OUT voltage in the flattened netlist?'],
    ['source','Predict the new output when the DC source drops from 10 V to 6 V.'],
    ['current','How much DC current does the original divider draw?']]
};
const tasks=Object.entries(circuits).flatMap(([circuit,items])=>items.map(([id,question])=>({
  id:'LAB-'+id,title:question,time:'10–20 minutes',file:'community/experiments/'+circuit+'/'+id+'.json',
  prompt:'[Inspect the original netlist](https://github.com/Berserk-hub150/CircuitCraft/blob/main/examples/'+circuit+'/circuit.cir). '+question+' Give a prediction (12–320 characters) and a reproducible calculation or simulation check (40–600 characters). Include units and assumptions. Use simulation only.',
  sample:{circuit,question,prediction:'REPLACE_ME',explanation:'REPLACE_ME'}
})));
module.exports={tasks,project:'CircuitCraft',repoName:'CircuitCraft',ci:'check.yml'};
