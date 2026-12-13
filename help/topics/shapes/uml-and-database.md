---
id: uml-and-database
title: UML, database and data flow shapes
summary: Draw UML diagrams, database models and data flows with the 17 stencils of Software and Database, and switch a line's kind from its menu.
keywords: uml, class, sequence, use case, activity, state, component, deployment, communication, database, entity, crow's foot, chen, idef1x, data flow, gane-sarson, yourdon
site: no
---
More Shapes > Software and Database holds the stencils for software and data models. **Software** has UML Class, UML Sequence, UML Use Case, UML Activity, UML State Machine, UML Component, UML Deployment, UML Communication, Data Flow Diagram Shapes, Gane-Sarson and Yourdon and Coad Notation. **Database** has UML Database Notation, Crow's Foot Database Notation, Chen's Database Notation, IDEF1X Database Notation, Entity Relationship and Object Relational.

## Open a stencil {#open}

1. In the Shapes window, choose **More Shapes**.
2. Choose **Software and Database**, then **Software** or **Database**.
3. Choose the stencil. It opens in the Shapes window, and its first shapes are its Quick Shapes.

The names some shapes had in older versions still find them: Subject finds Subsystem, Lifeline finds Object lifeline, Reply Message finds Return Message, Generalization finds Inheritance, Realization finds Interface Realization, Package finds Package (expanded), and Entity with Keys finds Entity. A drawing that holds a shape of an older version keeps it as it was saved.

## Connect the shapes {#connect}

Drag a line from the stencil and drop its ends on two shapes, or use the Connector tool. Actors, use cases, Chen's shapes and the Gane-Sarson shapes have no connection points: a line glues to their outline and follows the shape when it moves. A drawing that was saved with the connection points these shapes had before keeps them.

## Build a class from its members {#class}

**Class**, **Interface** and **Enumeration** are lists. Dropping one makes the shape with a member, a separator line and another member under its name: the attributes above the line, the operations below.

1. Drag **Class** from UML Class onto the page. It shows **ClassName** at the top and three items under it.
2. Select the class and type its name. Select an item and type to change that member. A member that needs more lines grows, and the items under it move down.
3. Drop a **Member** or a **Separator** on the class: it joins the list where its middle falls, or at the end when it falls just under the class, and takes the width of the class. Move an item out of the class to take it out of the list: it goes back to the width of its stencil shape. The class grows and shrinks with its items.
4. Drag the **Resize List** handle at the right edge to make the class wider or narrower. The sizing handles do not resize a class or an item.
5. Right-click the class: **Show Stereotype** (**Show Interface** on an Interface, **Show Enumeration** on an Enumeration) shows or hides the keyword above the name, and **Show Template Parameter** shows a box over the top right corner. The box is as wide as its words need, and a longer text widens it to the left. The class grows taller to make room for the box, and its top edge stays where it was.

A drawing from an earlier version keeps its classes as they were saved. Drop a new Class to get the list form.

## Build a Crow's Foot entity from its attributes {#entity}

**Entity** and **Entity With Attributes** in Crow's Foot Database Notation are lists too. Dropping one makes the entity with a primary key attribute, a key separator line and two attributes under its name.

1. Drag **Entity** from Crow's Foot Database Notation onto the page. It shows **Entity Name** at the top and four items under it.
2. Select the entity and type its name. A name of several lines makes the top band taller, and the attributes move down.
3. Select an attribute and type its name and type. An attribute that needs more lines grows, and the attributes under it move down.
4. Drop an **Attribute** or a **Primary Key Attribute** on the entity: it joins the list where its middle falls, or at the end when it falls just under the entity, and takes the width of the entity. Move an attribute out of the entity to take it out of the list. The entity grows and shrinks with its attributes.
5. Drag the **Resize List** handle at the right edge to make the entity wider or narrower.

A drawing from an earlier version keeps its entities as they were saved. Drop a new Entity to get the list form.

## Show a choice in a sequence diagram {#alternative}

**Alternative fragment** in UML Sequence is a list too. Dropping one makes a frame with **alt** in its tag and two operands under it, one for each choice. A dashed line marks the top of each operand.

1. Drag **Alternative fragment** from UML Sequence onto the page.
2. Select an operand and type its guard, such as **\[balance > 0\]** over the first and **\[else\]** over the second.
3. Drop an **Interaction operand** on the fragment to add a choice. It joins where its middle falls and takes the width of the fragment. Move an operand out of the fragment to take it out of the list.
4. Select an operand and drag its top or bottom handle to give it more room. The fragment is always as tall as its operands, so dragging the fragment's own top or bottom handle changes nothing.
5. Drag the **Resize list** handle at the right edge to make the fragment and its operands wider or narrower.

A drawing from an earlier version keeps its alternative fragments as they were saved. Drop a new one to get the list form.

## Change a line's kind {#kind}

Right-click a line to change what it says:

- On a UML class, component or deployment line, **Set Connector Type** turns it into an aggregation, association, composition, dependency, directed association, inheritance or realization. The ends and the dash change with it.
- On a use case line, **Set Connector Type** turns it into an association, a dependency or a generalization.
- On a sequence message, **Asynchronous**, **Message** and **Return Message** change its arrowhead and dash.
- On a crow's foot relationship, **Set Begin Symbol** and **Set End Symbol** choose zero or more, one or more, exactly one, or zero or one at that end.
- On a UML database relationship, **Set Begin Symbol** and **Set End Symbol** choose the UML end at that end.

Each change is one step that [Cmd+Z](key:Cmd+Z) takes back. The item in use is ticked.

## Switch a shape's figure {#figure}

- A Chen entity becomes weak or associative with **Set Weak Entity** and **Set Associative**, and a relationship identifying with **Set Identifying**.
- A Chen attribute becomes multivalued (a double oval), derived (a dotted oval) or a primary key (its name underlined) from its menu.
- Show Stereotype, Show Template Parameter, Show Multiplicity, Show Attribute Types and Show Destruction turn their setting on or off, and their item shows a tick while it is on.
- On a **Node**, **Artifact**, **Deployment Spec** or **Component** (and their instances) in UML Deployment, and on the **Component** in UML Component, **Show Stereotype** shows or hides the line above the name, such as **«device/environment»**, **«artifact»**, **«deployment spec»** or **«component»**.
- Apart from these shapes and the class, interface and enumeration, the shapes do not draw the part each item names yet.

## Name a node, an artifact or a component {#deployment-names}

A **Node**, **Artifact**, **Deployment Spec** or **Component** drops with a name made of its kind and a number, such as **Node1**. The number is the shape's **Label** value. Select the shape and type to give it a name of your own.

An instance shape (**Node Instance**, **Artifact Instance**, **Deployment Spec Instance** or **Component Instance**) drops with an underlined name such as **name : Node**. Select it and type the instance's name before the colon, and its type after it.

## What is not built yet {#not-yet}

- A UML Database Notation or IDEF1X entity is dropped as one shape: the attribute and separator shapes do not join it as a list.
- A Crow's Foot attribute shows its name alone: the key mark and the type column are not drawn.
- A UML Activity swimlane is dropped as one shape, not as a cross-functional structure.
- A note does not tie itself to a shape. Use a Note Link line to point at a shape.
- The multiplicity labels at a line's ends, and the curved centre-to-centre lines of data flow diagrams, are not drawn.
